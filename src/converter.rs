//! Core image discovery, transformation, metadata handling, and parallel conversion engine.

use std::collections::HashSet;
use std::fs::{self, File, FileTimes};
use std::io::{BufReader, BufWriter, Cursor, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use fast_image_resize::images::Image as FirImage;
use fast_image_resize::{FilterType, IntoImageView, PixelType, ResizeAlg, ResizeOptions, Resizer};
use gif::{DisposalMethod, Encoder as GifEncoder, Frame as GifFrame, Repeat};
use image::codecs::bmp::BmpEncoder;
use image::codecs::gif::GifDecoder;
use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType as PngFilterType, PngEncoder};
use image::{AnimationDecoder, DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};
use image_webp::WebPDecoder;
use img_parts::jpeg::Jpeg;
use img_parts::png::Png;
use img_parts::riff::{RiffChunk, RiffContent};
use img_parts::webp::WebP;
use img_parts::{Bytes, ImageEXIF, ImageICC};
use rayon::ThreadPoolBuilder;
use serde::{Deserialize, Serialize};
use tiff::encoder::colortype::{RGB8 as TiffRGB8, RGBA8 as TiffRGBA8};
use tiff::encoder::{Compression as TiffCompression, TiffEncoder};

use crate::wic;

pub const APP_NAME: &str = "Pro Image Converter";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEFAULT_NAME_PATTERN: &str = "{name}_{N}";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OutputFormat {
    Webp,
    Jpg,
    Png,
    Avif,
    Tiff,
    Bmp,
    Gif,
    Ico,
    Pdf,
}

impl OutputFormat {
    pub fn from_str_lossy(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "JPG" | "JPEG" => Some(Self::Jpg),
            "PNG" => Some(Self::Png),
            "WEBP" => Some(Self::Webp),
            "AVIF" => Some(Self::Avif),
            "TIFF" | "TIF" => Some(Self::Tiff),
            "BMP" => Some(Self::Bmp),
            "GIF" => Some(Self::Gif),
            "ICO" => Some(Self::Ico),
            "PDF" => Some(Self::Pdf),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Jpg => "JPG",
            Self::Png => "PNG",
            Self::Webp => "WEBP",
            Self::Avif => "AVIF",
            Self::Tiff => "TIFF",
            Self::Bmp => "BMP",
            Self::Gif => "GIF",
            Self::Ico => "ICO",
            Self::Pdf => "PDF",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Jpg => "jpg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
            Self::Tiff => "tiff",
            Self::Bmp => "bmp",
            Self::Gif => "gif",
            Self::Ico => "ico",
            Self::Pdf => "pdf",
        }
    }

    pub fn supports_alpha(self) -> bool {
        !matches!(self, Self::Jpg | Self::Bmp | Self::Pdf)
    }

    pub fn supports_animation(self) -> bool {
        matches!(self, Self::Webp | Self::Gif | Self::Tiff | Self::Pdf)
    }
}

pub const RAW_EXTENSIONS: &[&str] = &[
    "3fr", "arw", "bay", "cr2", "cr3", "crw", "dcr", "dng", "erf", "fff", "iiq", "k25", "kdc",
    "mef", "mos", "mrw", "nef", "nrw", "orf", "pef", "raf", "raw", "rw2", "rwl", "sr2", "srf",
    "srw", "x3f",
];

pub const RASTER_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jfif", "png", "webp", "gif", "bmp", "tiff", "tif", "ico", "tga", "pnm", "ppm",
    "pgm", "pbm", "qoi", "hdr", "dds", "exr", "ff", "avif", "heic", "heif", "hif",
];

pub const SVG_EXTENSIONS: &[&str] = &["svg", "svgz"];

pub fn is_supported_extension(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let lower = ext.to_ascii_lowercase();
    RASTER_EXTENSIONS.contains(&lower.as_str())
        || SVG_EXTENSIONS.contains(&lower.as_str())
        || RAW_EXTENSIONS.contains(&lower.as_str())
}

#[derive(Debug, Clone)]
pub struct ConversionOptions {
    pub input_folder: PathBuf,
    pub output_folder: PathBuf,
    pub output_format: OutputFormat,
    pub quality: u8,
    pub include_subfolders: bool,
    pub preserve_structure: bool,
    pub overwrite: bool,
    pub replace_original: bool,
    pub preserve_metadata: bool,
    pub strip_metadata: bool,
    pub preserve_timestamps: bool,
    pub preserve_animation: bool,
    pub resize_enabled: bool,
    pub max_width: Option<u32>,
    pub max_height: Option<u32>,
    pub allow_upscale: bool,
    pub background_color: String,
    pub name_pattern: Option<String>,
    /// Optional local clock timestamp sent by the UI so date/time tokens match Windows local time.
    pub timestamp: Option<DateTimeParts>,
    /// 0 = Auto (CPU threads), >0 = explicit worker thread count.
    pub worker_threads: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct DateTimeParts {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

impl DateTimeParts {
    pub fn now_utc() -> Self {
        // Howard Hinnant civil-from-days algorithm avoids pulling in chrono for timestamps.
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(1_767_225_600);
        let days = secs.div_euclid(86_400);
        let sod = secs.rem_euclid(86_400);
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = (z - era * 146_097) as u64;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe as i64 + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = (y + i64::from(m <= 2)) as i32;
        Self {
            year,
            month: m as u32,
            day: d as u32,
            hour: (sod / 3600) as u32,
            minute: ((sod % 3600) / 60) as u32,
            second: (sod % 60) as u32,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PatternContext {
    pub index: usize,
    pub ts: DateTimeParts,
    pub out_format: OutputFormat,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            input_folder: PathBuf::new(),
            output_folder: PathBuf::new(),
            output_format: OutputFormat::Webp,
            quality: 90,
            include_subfolders: true,
            preserve_structure: true,
            overwrite: false,
            replace_original: false,
            preserve_metadata: true,
            strip_metadata: false,
            preserve_timestamps: true,
            preserve_animation: true,
            resize_enabled: false,
            max_width: Some(1920),
            max_height: None,
            allow_upscale: false,
            background_color: "#FFFFFF".into(),
            name_pattern: None,
            timestamp: None,
            worker_threads: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConversionResult {
    pub source: PathBuf,
    pub file_name: String,
    pub destination: Option<PathBuf>,
    pub success: bool,
    pub skipped: bool,
    pub message: String,
    pub source_bytes: u64,
    pub output_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredFile {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub modified_ns: u128,
}

#[derive(Debug, Clone, Serialize)]
pub struct CapabilityReport {
    pub core_codecs: bool,
    pub svg: bool,
    pub avif_encode: bool,
    pub wic_heic: bool,
    pub wic_avif: bool,
    pub wic_raw: bool,
}

pub fn detect_capabilities() -> CapabilityReport {
    let wic = wic::probe_capabilities();
    CapabilityReport {
        core_codecs: true,
        svg: true,
        avif_encode: true,
        wic_heic: wic.heic_decode,
        wic_avif: wic.avif_decode,
        wic_raw: wic.raw_decode,
    }
}

pub fn parse_hex_color(color: &str) -> Result<[u8; 3], String> {
    let trimmed = color.trim();
    let hex = trimmed
        .strip_prefix('#')
        .ok_or_else(|| "Color must start with #.".to_string())?;
    if hex.len() == 3 {
        let mut out = [0u8; 3];
        for (i, ch) in hex.chars().enumerate() {
            let v = ch
                .to_digit(16)
                .ok_or_else(|| "Invalid hex color character.".to_string())? as u8;
            out[i] = v * 17;
        }
        return Ok(out);
    }
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16)
            .map_err(|_| "Invalid hex color.".to_string())?;
        let g = u8::from_str_radix(&hex[2..4], 16)
            .map_err(|_| "Invalid hex color.".to_string())?;
        let b = u8::from_str_radix(&hex[4..6], 16)
            .map_err(|_| "Invalid hex color.".to_string())?;
        return Ok([r, g, b]);
    }
    Err("Invalid hex color length.".to_string())
}

const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn is_windows_reserved_stem(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or(name).trim();
    WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| base.eq_ignore_ascii_case(reserved))
}

fn sanitize_segment(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?') || (ch as u32) < 32 {
                '_'
            } else {
                ch
            }
        })
        .collect();
    cleaned.trim().trim_end_matches('.').to_string()
}

pub fn pattern_needs_dimensions(pattern: &str) -> bool {
    pattern.contains("{W}") || pattern.contains("{H}")
}

/// Expand supported placeholders and `* -> _` into a safe Windows filename stem.
pub fn output_stem_with_context(pattern: &str, source: &Path, ctx: PatternContext) -> Result<String, &'static str> {
    let mut literal = String::with_capacity(pattern.len());
    let mut expanded = String::with_capacity(pattern.len() + 24);
    let source_stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let source_ext = source
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let folder_name = source
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .map(sanitize_segment)
        .unwrap_or_default();

    let bytes = pattern.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            let rest = &pattern[i..];
            let replacement: Option<(usize, String)> = if rest.starts_with("{Y}") {
                Some((3, format!("{:04}", ctx.ts.year)))
            } else if rest.starts_with("{M}") {
                Some((3, format!("{:02}", ctx.ts.month)))
            } else if rest.starts_with("{D}") {
                Some((3, format!("{:02}", ctx.ts.day)))
            } else if rest.starts_with("{date}") {
                Some((6, format!("{:04}-{:02}-{:02}", ctx.ts.year, ctx.ts.month, ctx.ts.day)))
            } else if rest.starts_with("{time}") {
                Some((6, format!("{:02}-{:02}-{:02}", ctx.ts.hour, ctx.ts.minute, ctx.ts.second)))
            } else if rest.starts_with("{N}") {
                Some((3, ctx.index.to_string()))
            } else if rest.starts_with("{NN}") {
                Some((4, format!("{:02}", ctx.index)))
            } else if rest.starts_with("{NNN}") {
                Some((5, format!("{:03}", ctx.index)))
            } else if rest.starts_with("{NNNN}") {
                Some((6, format!("{:04}", ctx.index)))
            } else if rest.starts_with("{name}") {
                Some((6, source_stem.to_string()))
            } else if rest.starts_with("{ext}") {
                Some((5, source_ext.clone()))
            } else if rest.starts_with("{fmt}") {
                Some((5, ctx.out_format.extension().to_string()))
            } else if rest.starts_with("{folder}") {
                Some((8, folder_name.clone()))
            } else if rest.starts_with("{W}") {
                Some((3, ctx.width.unwrap_or(0).to_string()))
            } else if rest.starts_with("{H}") {
                Some((3, ctx.height.unwrap_or(0).to_string()))
            } else {
                None
            };
            if let Some((len, val)) = replacement {
                expanded.push_str(&val);
                i += len;
                continue;
            }
            return Err("Unknown placeholder. Click Help to see supported tokens.");
        }
        if bytes[i] == b'}' {
            return Err("Unknown placeholder. Click Help to see supported tokens.");
        }
        let ch = pattern[i..].chars().next().unwrap();
        literal.push(ch);
        expanded.push(if ch == '*' { '_' } else { ch });
        i += ch.len_utf8();
    }

    if literal
        .chars()
        .any(|ch| matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?') || (ch as u32) < 32)
    {
        return Err("The pattern contains an invalid filename character.");
    }

    let trimmed = expanded.trim().to_string();
    if trimmed.is_empty() || trimmed.ends_with('.') || is_windows_reserved_stem(&trimmed) {
        return Err("Choose a valid, nonempty filename.");
    }
    Ok(trimmed)
}

#[cfg(test)]
pub fn output_stem(pattern: &str, source: &Path, index: usize, year: i32) -> Result<String, &'static str> {
    output_stem_with_context(
        pattern,
        source,
        PatternContext {
            index,
            ts: DateTimeParts {
                year,
                month: 1,
                day: 1,
                hour: 0,
                minute: 0,
                second: 0,
            },
            out_format: OutputFormat::Webp,
            width: Some(1920),
            height: Some(1080),
        },
    )
}

#[cfg(test)]
pub fn current_gregorian_year() -> i32 {
    DateTimeParts::now_utc().year
}

fn normalize_for_prefix(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

fn paths_match_case_insensitive(a: &Path, b: &Path) -> bool {
    a.to_string_lossy()
        .eq_ignore_ascii_case(&b.to_string_lossy())
}

pub fn discover_files(
    input_root: &Path,
    output_folder: &Path,
    include_subfolders: bool,
    cancel: &AtomicBool,
) -> Vec<DiscoveredFile> {
    if !input_root.is_dir() {
        return Vec::new();
    }

    let root = normalize_for_prefix(input_root);
    let output = normalize_for_prefix(output_folder);

    // Exclude output directory when nested inside input so generated files are never re-scanned.
    let excluded_prefix: Option<PathBuf> = if !paths_match_case_insensitive(&output, &root)
        && output.starts_with(&root)
    {
        Some(output)
    } else {
        None
    };

    let mut stack = vec![root.clone()];
    let mut found = Vec::new();

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            // Skip symlinks to match Python's follow_symlinks=False safety.
            if ft.is_symlink() {
                continue;
            }
            let path = entry.path();
            if ft.is_dir() {
                if include_subfolders {
                    if let Some(ref excl) = excluded_prefix {
                        if paths_match_case_insensitive(&path, excl) || path.starts_with(excl) {
                            continue;
                        }
                    }
                    stack.push(path);
                }
                continue;
            }
            if !ft.is_file() || !is_supported_extension(&path) {
                continue;
            }
            if let Some(ref excl) = excluded_prefix {
                if path.starts_with(excl) {
                    continue;
                }
            }
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            let modified_ns = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_string();
            found.push(DiscoveredFile {
                path,
                name,
                size: meta.len(),
                modified_ns,
            });
        }
    }

    found.sort_by(|a, b| {
        a.path
            .to_string_lossy()
            .to_lowercase()
            .cmp(&b.path.to_string_lossy().to_lowercase())
    });
    found
}

#[derive(Debug, Default, Clone)]
struct ImageMetadata {
    exif: Option<Vec<u8>>,
    icc: Option<Vec<u8>>,
    xmp: Option<Vec<u8>>,
    orientation: u16,
}

#[derive(Debug, Clone)]
struct FramePayload {
    image: DynamicImage,
    delay_ms: u32,
    disposal: DisposalMethod,
}

/// Read EXIF TIFF Orientation (tag 0x0112) and optionally reset it to 1 after pixel rotation.
fn process_exif_orientation(exif_bytes: &mut [u8], reset_to_normal: bool) -> u16 {
    let offset = if exif_bytes.starts_with(b"Exif\0\0") { 6 } else { 0 };
    if exif_bytes.len() < offset + 8 {
        return 1;
    }
    let tiff = &mut exif_bytes[offset..];
    let little_endian = match &tiff[0..2] {
        b"II" => true,
        b"MM" => false,
        _ => return 1,
    };
    let read_u16 = |b: &[u8], i: usize| -> Option<u16> {
        let slice: [u8; 2] = b.get(i..i + 2)?.try_into().ok()?;
        Some(if little_endian {
            u16::from_le_bytes(slice)
        } else {
            u16::from_be_bytes(slice)
        })
    };
    let read_u32 = |b: &[u8], i: usize| -> Option<u32> {
        let slice: [u8; 4] = b.get(i..i + 4)?.try_into().ok()?;
        Some(if little_endian {
            u32::from_le_bytes(slice)
        } else {
            u32::from_be_bytes(slice)
        })
    };

    if read_u16(tiff, 2) != Some(42) {
        return 1;
    }
    let Some(ifd0) = read_u32(tiff, 4).map(|v| v as usize) else {
        return 1;
    };
    let Some(count) = read_u16(tiff, ifd0).map(|v| v as usize) else {
        return 1;
    };

    for idx in 0..count {
        let entry = ifd0 + 2 + idx * 12;
        if entry + 12 > tiff.len() {
            break;
        }
        if read_u16(tiff, entry) == Some(0x0112) {
            let value = read_u16(tiff, entry + 8).unwrap_or(1);
            if reset_to_normal {
                let one = if little_endian { 1u16.to_le_bytes() } else { 1u16.to_be_bytes() };
                tiff[entry + 8] = one[0];
                tiff[entry + 9] = one[1];
            }
            return value;
        }
    }
    1
}

fn apply_orientation(img: DynamicImage, orientation: u16) -> DynamicImage {
    match orientation {
        2 => img.fliph(),
        3 => img.rotate180(),
        4 => img.flipv(),
        5 => img.rotate90().fliph(),
        6 => img.rotate90(),
        7 => img.rotate270().fliph(),
        8 => img.rotate270(),
        _ => img,
    }
}

fn riff_data(chunk: &RiffChunk) -> Option<&[u8]> {
    match chunk.content() {
        RiffContent::Data(b) => Some(b.as_ref()),
        _ => None,
    }
}

fn extract_metadata(bytes: &[u8], ext: &str) -> ImageMetadata {
    let mut meta = ImageMetadata {
        orientation: 1,
        ..Default::default()
    };
    let raw = Bytes::copy_from_slice(bytes);

    match ext {
        "jpg" | "jpeg" | "jfif" => {
            if let Ok(jpeg) = Jpeg::from_bytes(raw) {
                meta.icc = jpeg.icc_profile().map(|b| b.to_vec());
                if let Some(exif) = jpeg.exif() {
                    let mut buf = exif.to_vec();
                    meta.orientation = process_exif_orientation(&mut buf, true);
                    meta.exif = Some(buf);
                }
                for seg in jpeg.segments_by_marker(img_parts::jpeg::markers::APP1) {
                    if seg.contents().starts_with(b"http://ns.adobe.com/xap/1.0/\0") {
                        meta.xmp = Some(seg.contents().to_vec());
                        break;
                    }
                }
            }
        }
        "png" => {
            if let Ok(png) = Png::from_bytes(raw) {
                meta.icc = png.icc_profile().map(|b| b.to_vec());
                if let Some(exif) = png.exif() {
                    let mut buf = exif.to_vec();
                    meta.orientation = process_exif_orientation(&mut buf, true);
                    meta.exif = Some(buf);
                }
            }
        }
        "webp" => {
            if let Ok(webp) = WebP::from_bytes(raw) {
                meta.icc = webp.icc_profile().map(|b| b.to_vec());
                if let Some(exif) = webp.exif() {
                    let mut buf = exif.to_vec();
                    meta.orientation = process_exif_orientation(&mut buf, true);
                    meta.exif = Some(buf);
                }
                if let Some(data) = webp.chunk_by_id(*b"XMP ").and_then(riff_data) {
                    meta.xmp = Some(data.to_vec());
                }
            }
        }
        _ => {}
    }

    meta
}

fn load_svg(path: &Path) -> Result<DynamicImage, String> {
    let data = fs::read(path).map_err(|e| format!("Could not read SVG: {e}"))?;
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(&data, &opt)
        .map_err(|e| format!("Invalid SVG file: {e}"))?;
    let size = tree.size().to_int_size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width(), size.height())
        .ok_or_else(|| "Failed to allocate SVG raster buffer.".to_string())?;
    resvg::render(&tree, resvg::tiny_skia::Transform::default(), &mut pixmap.as_mut());

    // tiny_skia renders premultiplied RGBA; unpremultiply into straight RGBA for image encoders.
    let mut rgba = pixmap.take();
    for px in rgba.chunks_exact_mut(4) {
        let a = px[3];
        if a > 0 && a < 255 {
            let alpha = a as u16;
            px[0] = ((px[0] as u16 * 255) / alpha).min(255) as u8;
            px[1] = ((px[1] as u16 * 255) / alpha).min(255) as u8;
            px[2] = ((px[2] as u16 * 255) / alpha).min(255) as u8;
        }
    }
    let img = RgbaImage::from_raw(size.width(), size.height(), rgba)
        .ok_or_else(|| "Failed to create RGBA image from SVG.".to_string())?;
    Ok(DynamicImage::ImageRgba8(img))
}

fn decode_source(
    path: &Path,
    preserve_animation: bool,
    output_format: OutputFormat,
) -> Result<(Vec<FramePayload>, ImageMetadata), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if SVG_EXTENSIONS.contains(&ext.as_str()) {
        let img = load_svg(path)?;
        return Ok((
            vec![FramePayload {
                image: img,
                delay_ms: 100,
                disposal: DisposalMethod::Background,
            }],
            ImageMetadata {
                orientation: 1,
                ..Default::default()
            },
        ));
    }

    if RAW_EXTENSIONS.contains(&ext.as_str()) || matches!(ext.as_str(), "heic" | "heif" | "hif") {
        let img = wic::decode_with_wic(path)?;
        return Ok((
            vec![FramePayload {
                image: img,
                delay_ms: 100,
                disposal: DisposalMethod::Background,
            }],
            ImageMetadata {
                orientation: 1,
                ..Default::default()
            },
        ));
    }

    let raw_bytes = fs::read(path).map_err(|e| format!("Failed to read file: {e}"))?;
    let meta = extract_metadata(&raw_bytes, &ext);

    let want_anim = preserve_animation && output_format.supports_animation();

    if want_anim && ext == "gif" {
        if let Ok(decoder) = GifDecoder::new(Cursor::new(&raw_bytes)) {
            if let Ok(frames) = decoder.into_frames().collect_frames() {
                if frames.len() > 1 {
                    let payloads = frames
                        .into_iter()
                        .map(|f| {
                            let (num, den) = f.delay().numer_denom_ms();
                            let delay_ms = if den == 0 { 100 } else { (num / den).max(10) };
                            FramePayload {
                                image: DynamicImage::ImageRgba8(f.into_buffer()),
                                delay_ms,
                                disposal: DisposalMethod::Background,
                            }
                        })
                        .collect();
                    return Ok((payloads, meta));
                }
            }
        }
    }

    if want_anim && ext == "webp" {
        if let Ok(mut decoder) = WebPDecoder::new(Cursor::new(&raw_bytes)) {
            if decoder.is_animated() && decoder.num_frames() > 1 {
                let (w, h) = decoder.dimensions();
                let buf_len = decoder
                    .output_buffer_size()
                    .unwrap_or((w as usize) * (h as usize) * 4);
                let has_alpha = decoder.has_alpha();
                let count = decoder.num_frames();
                let mut payloads = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    let mut buf = vec![0u8; buf_len];
                    if let Ok(delay) = decoder.read_frame(&mut buf) {
                        let image = if has_alpha {
                            RgbaImage::from_raw(w, h, buf)
                                .map(DynamicImage::ImageRgba8)
                                .ok_or_else(|| "Invalid WebP frame buffer.".to_string())?
                        } else {
                            image::RgbImage::from_raw(w, h, buf)
                                .map(DynamicImage::ImageRgb8)
                                .ok_or_else(|| "Invalid WebP RGB frame buffer.".to_string())?
                        };
                        payloads.push(FramePayload {
                            image,
                            delay_ms: delay.max(10),
                            disposal: DisposalMethod::Background,
                        });
                    }
                }
                if payloads.len() > 1 {
                    return Ok((payloads, meta));
                }
            }
        }
    }

    let img = match image::load_from_memory(&raw_bytes) {
        Ok(img) => img,
        Err(primary_err) => wic::decode_with_wic(path)
            .map_err(|_| format!("Unrecognized or corrupt image ({primary_err})"))?,
    };

    Ok((
        vec![FramePayload {
            image: img,
            delay_ms: 100,
            disposal: DisposalMethod::Background,
        }],
        meta,
    ))
}

fn resize_image(img: DynamicImage, opts: &ConversionOptions) -> Result<DynamicImage, String> {
    if !opts.resize_enabled {
        return Ok(img);
    }
    let src_w = img.width().max(1);
    let src_h = img.height().max(1);
    let scale = match (opts.max_width, opts.max_height) {
        (Some(tw), Some(th)) => (tw as f64 / src_w as f64).min(th as f64 / src_h as f64),
        (Some(tw), None) => tw as f64 / src_w as f64,
        (None, Some(th)) => th as f64 / src_h as f64,
        (None, None) => return Ok(img),
    };
    let clamped_scale = if opts.allow_upscale {
        scale
    } else {
        scale.min(1.0)
    };
    let dst_w = ((src_w as f64 * clamped_scale).round() as u32).max(1);
    let dst_h = ((src_h as f64 * clamped_scale).round() as u32).max(1);
    if dst_w == src_w && dst_h == src_h {
        return Ok(img);
    }

    let has_alpha = img.color().has_alpha();
    let rgba_or_rgb = if has_alpha {
        DynamicImage::ImageRgba8(img.to_rgba8())
    } else {
        DynamicImage::ImageRgb8(img.to_rgb8())
    };
    let pt = rgba_or_rgb
        .pixel_type()
        .unwrap_or(if has_alpha { PixelType::U8x4 } else { PixelType::U8x3 });
    let mut dst = FirImage::new(dst_w, dst_h, pt);
    let mut resizer = Resizer::new();
    let resize_opts = ResizeOptions::new()
        .resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3))
        .use_alpha(has_alpha);
    resizer
        .resize(&rgba_or_rgb, &mut dst, &resize_opts)
        .map_err(|e| format!("Resize failed: {e}"))?;

    if has_alpha {
        RgbaImage::from_raw(dst_w, dst_h, dst.into_vec())
            .map(DynamicImage::ImageRgba8)
            .ok_or_else(|| "Failed to build resized RGBA image.".to_string())
    } else {
        image::RgbImage::from_raw(dst_w, dst_h, dst.into_vec())
            .map(DynamicImage::ImageRgb8)
            .ok_or_else(|| "Failed to build resized RGB image.".to_string())
    }
}

fn flatten_onto_background(img: DynamicImage, bg: [u8; 3]) -> DynamicImage {
    if !img.color().has_alpha() {
        return DynamicImage::ImageRgb8(img.to_rgb8());
    }
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut rgb = image::RgbImage::new(w, h);
    for (src, dst) in rgba.pixels().zip(rgb.pixels_mut()) {
        let a = src[3] as u32;
        if a == 255 {
            *dst = image::Rgb([src[0], src[1], src[2]]);
        } else if a == 0 {
            *dst = image::Rgb(bg);
        } else {
            let inv = 255 - a;
            dst[0] = ((src[0] as u32 * a + bg[0] as u32 * inv + 127) / 255) as u8;
            dst[1] = ((src[1] as u32 * a + bg[1] as u32 * inv + 127) / 255) as u8;
            dst[2] = ((src[2] as u32 * a + bg[2] as u32 * inv + 127) / 255) as u8;
        }
    }
    DynamicImage::ImageRgb8(rgb)
}

fn prepare_frame(
    frame: FramePayload,
    orientation: u16,
    opts: &ConversionOptions,
    bg: [u8; 3],
) -> Result<FramePayload, String> {
    let oriented = apply_orientation(frame.image, orientation);
    let resized = resize_image(oriented, opts)?;
    let final_img = if !opts.output_format.supports_alpha() {
        flatten_onto_background(resized, bg)
    } else {
        resized
    };
    Ok(FramePayload {
        image: final_img,
        delay_ms: frame.delay_ms,
        disposal: frame.disposal,
    })
}

fn encode_webp_static(
    img: &DynamicImage,
    quality: u8,
    meta: Option<&ImageMetadata>,
) -> Result<Vec<u8>, String> {
    let w = i32::try_from(img.width()).map_err(|_| "Image width exceeds WebP limits.".to_string())?;
    let h = i32::try_from(img.height()).map_err(|_| "Image height exceeds WebP limits.".to_string())?;
    if w <= 0 || h <= 0 || w > 16383 || h > 16383 {
        return Err("WebP dimensions must be between 1x1 and 16383x16383.".into());
    }

    let has_alpha = img.color().has_alpha();
    let lossless = quality >= 100;
    let raw_pixels = if has_alpha {
        img.to_rgba8().into_raw()
    } else {
        img.to_rgb8().into_raw()
    };

    // Use Google's libwebp encoder with method=2 so batch speed stays fast while matching Chrome/Pillow quality ratios.
    let encoded = unsafe {
        let mut config = libwebp_sys::WebPConfig::new_with_preset(
            libwebp_sys::WebPPreset::WEBP_PRESET_DEFAULT,
            quality as f32,
        )
        .map_err(|_| "WebP config init failed.".to_string())?;
        if lossless {
            if libwebp_sys::WebPConfigLosslessPreset(&mut config, 2) == 0 {
                return Err("WebP lossless config failed.".into());
            }
        } else {
            config.method = 2;
        }
        config.thread_level = 0; // Parallelism is handled across files by rayon.
        if libwebp_sys::WebPValidateConfig(&config) == 0 {
            return Err("Invalid WebP encoder configuration.".into());
        }

        let mut picture = libwebp_sys::WebPPicture::new()
            .map_err(|_| "WebP picture init failed.".to_string())?;
        picture.width = w;
        picture.height = h;
        picture.use_argb = if lossless { 1 } else { 0 };

        let imported = if has_alpha {
            libwebp_sys::WebPPictureImportRGBA(&mut picture, raw_pixels.as_ptr(), w * 4)
        } else {
            libwebp_sys::WebPPictureImportRGB(&mut picture, raw_pixels.as_ptr(), w * 3)
        };
        if imported == 0 {
            libwebp_sys::WebPPictureFree(&mut picture);
            return Err("WebP pixel import failed.".into());
        }

        let mut writer = std::mem::zeroed::<libwebp_sys::WebPMemoryWriter>();
        libwebp_sys::WebPMemoryWriterInit(&mut writer);
        picture.writer = Some(libwebp_sys::WebPMemoryWrite);
        picture.custom_ptr = &mut writer as *mut _ as *mut core::ffi::c_void;

        let ok = libwebp_sys::WebPEncode(&config, &mut picture);
        let result: Result<Vec<u8>, String> =
            if ok != 0 && !writer.mem.is_null() && writer.size > 0 {
            Ok(std::slice::from_raw_parts(writer.mem, writer.size).to_vec())
        } else {
            Err("WebP encode error.".into())
        };
        libwebp_sys::WebPMemoryWriterClear(&mut writer);
        libwebp_sys::WebPPictureFree(&mut picture);
        result?
    };

    if let Some(m) = meta {
        if m.icc.is_some() || m.exif.is_some() || m.xmp.is_some() {
            return mux_webp_metadata(&encoded, img.width(), img.height(), m);
        }
    }
    Ok(encoded)
}

fn mux_webp_metadata(
    raw_webp: &[u8],
    width: u32,
    height: u32,
    meta: &ImageMetadata,
) -> Result<Vec<u8>, String> {
    let parsed = WebP::from_bytes(Bytes::copy_from_slice(raw_webp))
        .map_err(|e| format!("WebP mux error: {e}"))?;

    let alph = parsed.chunk_by_id(*b"ALPH").and_then(riff_data);
    let vp8 = parsed.chunk_by_id(*b"VP8 ").and_then(riff_data);
    let vp8l = parsed.chunk_by_id(*b"VP8L").and_then(riff_data);
    let has_alpha_flag = parsed
        .chunk_by_id(*b"VP8X")
        .and_then(riff_data)
        .and_then(|d| d.first().copied())
        .map(|f| (f & 0x10) != 0)
        .unwrap_or(alph.is_some());

    let mut flags: u8 = 0;
    if meta.icc.is_some() {
        flags |= 0x20;
    }
    if has_alpha_flag || alph.is_some() {
        flags |= 0x10;
    }
    if meta.exif.is_some() {
        flags |= 0x08;
    }
    if meta.xmp.is_some() {
        flags |= 0x04;
    }

    let mut body = Vec::new();
    let mut vp8x = [0u8; 10];
    vp8x[0] = flags;
    vp8x[4..7].copy_from_slice(&(width.max(1) - 1).to_le_bytes()[..3]);
    vp8x[7..10].copy_from_slice(&(height.max(1) - 1).to_le_bytes()[..3]);
    write_riff_chunk(&mut body, b"VP8X", &vp8x);

    if let Some(ref icc) = meta.icc {
        write_riff_chunk(&mut body, b"ICCP", icc);
    }
    if let Some(data) = alph {
        write_riff_chunk(&mut body, b"ALPH", data);
    }
    if let Some(data) = vp8 {
        write_riff_chunk(&mut body, b"VP8 ", data);
    } else if let Some(data) = vp8l {
        write_riff_chunk(&mut body, b"VP8L", data);
    } else {
        return Err("Missing WebP image payload chunk.".into());
    }
    if let Some(ref exif) = meta.exif {
        write_riff_chunk(&mut body, b"EXIF", exif);
    }
    if let Some(ref xmp) = meta.xmp {
        write_riff_chunk(&mut body, b"XMP ", xmp);
    }

    let mut out = Vec::with_capacity(body.len() + 12);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((body.len() + 4) as u32).to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&body);
    Ok(out)
}

fn write_riff_chunk(out: &mut Vec<u8>, id: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(id);
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    if payload.len() % 2 == 1 {
        out.push(0);
    }
}

fn encode_webp_animated(
    frames: &[FramePayload],
    quality: u8,
    meta: Option<&ImageMetadata>,
) -> Result<Vec<u8>, String> {
    let first = &frames[0].image;
    let width = first.width();
    let height = first.height();
    let any_alpha = frames.iter().any(|f| f.image.color().has_alpha());

    let mut body = Vec::new();
    let mut flags: u8 = 0x02; // ANIM bit
    if any_alpha {
        flags |= 0x10;
    }
    if let Some(m) = meta {
        if m.icc.is_some() {
            flags |= 0x20;
        }
        if m.exif.is_some() {
            flags |= 0x08;
        }
        if m.xmp.is_some() {
            flags |= 0x04;
        }
    }

    let mut vp8x = [0u8; 10];
    vp8x[0] = flags;
    vp8x[4..7].copy_from_slice(&(width - 1).to_le_bytes()[..3]);
    vp8x[7..10].copy_from_slice(&(height - 1).to_le_bytes()[..3]);
    write_riff_chunk(&mut body, b"VP8X", &vp8x);

    if let Some(m) = meta {
        if let Some(ref icc) = m.icc {
            write_riff_chunk(&mut body, b"ICCP", icc);
        }
    }

    // ANIM chunk: BGRA background (0) + loop count (0 = infinite)
    write_riff_chunk(&mut body, b"ANIM", &[0, 0, 0, 0, 0, 0]);

    for frame in frames {
        let single = encode_webp_static(&frame.image, quality, None)?;
        let parsed = WebP::from_bytes(Bytes::from(single))
            .map_err(|e| format!("WebP animation mux error: {e}"))?;

        let mut anmf = Vec::new();
        // Frame X=0, Y=0 (3 bytes each)
        anmf.extend_from_slice(&[0u8; 6]);
        let fw = frame.image.width().max(1) - 1;
        let fh = frame.image.height().max(1) - 1;
        anmf.extend_from_slice(&fw.to_le_bytes()[..3]);
        anmf.extend_from_slice(&fh.to_le_bytes()[..3]);
        anmf.extend_from_slice(&frame.delay_ms.to_le_bytes()[..3]);
        // Flags: blending=0 (use alpha), disposal=1 (dispose to background)
        anmf.push(1);

        if let Some(data) = parsed.chunk_by_id(*b"ALPH").and_then(riff_data) {
            write_riff_chunk(&mut anmf, b"ALPH", data);
        }
        if let Some(data) = parsed.chunk_by_id(*b"VP8 ").and_then(riff_data) {
            write_riff_chunk(&mut anmf, b"VP8 ", data);
        } else if let Some(data) = parsed.chunk_by_id(*b"VP8L").and_then(riff_data) {
            write_riff_chunk(&mut anmf, b"VP8L", data);
        }
        write_riff_chunk(&mut body, b"ANMF", &anmf);
    }

    if let Some(m) = meta {
        if let Some(ref exif) = m.exif {
            write_riff_chunk(&mut body, b"EXIF", exif);
        }
        if let Some(ref xmp) = m.xmp {
            write_riff_chunk(&mut body, b"XMP ", xmp);
        }
    }

    let mut out = Vec::with_capacity(body.len() + 12);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((body.len() + 4) as u32).to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&body);
    Ok(out)
}

fn encode_jpeg_bytes(img: &DynamicImage, quality: u8, meta: Option<&ImageMetadata>) -> Result<Vec<u8>, String> {
    let rgb = img.to_rgb8();
    let mut raw = Vec::new();
    JpegEncoder::new_with_quality(&mut raw, quality)
        .encode(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
        .map_err(|e| format!("JPEG encode error: {e}"))?;

    if let Some(m) = meta {
        if m.exif.is_some() || m.icc.is_some() || m.xmp.is_some() {
            if let Ok(mut jpeg) = Jpeg::from_bytes(Bytes::from(raw.clone())) {
                if let Some(ref icc) = m.icc {
                    jpeg.set_icc_profile(Some(Bytes::copy_from_slice(icc)));
                }
                if let Some(ref exif) = m.exif {
                    jpeg.set_exif(Some(Bytes::copy_from_slice(exif)));
                }
                if let Some(ref xmp) = m.xmp {
                    let seg = img_parts::jpeg::JpegSegment::new_with_contents(
                        img_parts::jpeg::markers::APP1,
                        Bytes::copy_from_slice(xmp),
                    );
                    jpeg.segments_mut().insert(1, seg);
                }
                let mut out = Vec::new();
                if jpeg.encoder().write_to(&mut out).is_ok() {
                    return Ok(out);
                }
            }
        }
    }
    Ok(raw)
}

fn encode_png_bytes(img: &DynamicImage, quality: u8, meta: Option<&ImageMetadata>) -> Result<Vec<u8>, String> {
    let compression = if quality >= 70 {
        CompressionType::Fast
    } else if quality >= 35 {
        CompressionType::Default
    } else {
        CompressionType::Best
    };
    let mut raw = Vec::new();
    let encoder = PngEncoder::new_with_quality(&mut raw, compression, PngFilterType::Adaptive);
    if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        encoder
            .write_image(rgba.as_raw(), rgba.width(), rgba.height(), ExtendedColorType::Rgba8)
            .map_err(|e| format!("PNG encode error: {e}"))?;
    } else {
        let rgb = img.to_rgb8();
        encoder
            .write_image(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
            .map_err(|e| format!("PNG encode error: {e}"))?;
    }

    if let Some(m) = meta {
        if m.exif.is_some() || m.icc.is_some() {
            if let Ok(mut png) = Png::from_bytes(Bytes::from(raw.clone())) {
                if let Some(ref icc) = m.icc {
                    png.set_icc_profile(Some(Bytes::copy_from_slice(icc)));
                }
                if let Some(ref exif) = m.exif {
                    png.set_exif(Some(Bytes::copy_from_slice(exif)));
                }
                let mut out = Vec::new();
                if png.encoder().write_to(&mut out).is_ok() {
                    return Ok(out);
                }
            }
        }
    }
    Ok(raw)
}

fn encode_ico_bytes(img: &DynamicImage) -> Result<Vec<u8>, String> {
    let rgba = img.to_rgba8();
    let max_dim = rgba.width().max(rgba.height());
    let targets: Vec<u32> = [256u32, 128, 64, 48, 32, 16]
        .into_iter()
        .filter(|&s| s <= max_dim)
        .collect();
    let sizes = if targets.is_empty() {
        vec![max_dim.clamp(1, 256)]
    } else {
        targets
    };

    let src = DynamicImage::ImageRgba8(rgba);
    let mut frames = Vec::with_capacity(sizes.len());
    for size in sizes {
        let scaled = if src.width() == size && src.height() == size {
            src.clone()
        } else {
            let scale = (size as f64 / src.width() as f64).min(size as f64 / src.height() as f64);
            let w = ((src.width() as f64 * scale).round() as u32).clamp(1, 256);
            let h = ((src.height() as f64 * scale).round() as u32).clamp(1, 256);
            let mut dst = FirImage::new(w, h, PixelType::U8x4);
            let mut resizer = Resizer::new();
            resizer
                .resize(
                    &src,
                    &mut dst,
                    &ResizeOptions::new()
                        .resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3))
                        .use_alpha(true),
                )
                .map_err(|e| format!("ICO resize error: {e}"))?;
            DynamicImage::ImageRgba8(
                RgbaImage::from_raw(w, h, dst.into_vec())
                    .ok_or_else(|| "ICO buffer error.".to_string())?,
            )
        };
        let buf = scaled.to_rgba8();
        let frame = IcoFrame::as_png(buf.as_raw(), buf.width(), buf.height(), ExtendedColorType::Rgba8)
            .map_err(|e| format!("ICO frame error: {e}"))?;
        frames.push(frame);
    }

    let mut out = Vec::new();
    IcoEncoder::new(&mut out)
        .encode_images(&frames)
        .map_err(|e| format!("ICO encode error: {e}"))?;
    Ok(out)
}

fn encode_pdf_bytes(frames: &[FramePayload], quality: u8) -> Result<Vec<u8>, String> {
    let jpeg_quality = quality.max(85);
    struct PdfPage {
        w_px: u32,
        h_px: u32,
        jpeg: Vec<u8>,
    }
    let mut pages = Vec::with_capacity(frames.len());
    for f in frames {
        let jpeg = encode_jpeg_bytes(&f.image, jpeg_quality, None)?;
        pages.push(PdfPage {
            w_px: f.image.width().max(1),
            h_px: f.image.height().max(1),
            jpeg,
        });
    }

    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = vec![0usize]; // object 0 is free

    let n = pages.len();
    // Object IDs: 1 = Catalog, 2 = Pages, then 3 objects per page (Page, Contents, Image).
    let write_obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, id: usize, body: &[u8]| {
        offsets.push(out.len());
        let header = format!("{id} 0 obj\n");
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    };

    write_obj(&mut pdf, &mut offsets, 1, b"<< /Type /Catalog /Pages 2 0 R >>");

    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 3 + i * 3)).collect();
    let pages_dict = format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), n);
    write_obj(&mut pdf, &mut offsets, 2, pages_dict.as_bytes());

    for (i, page) in pages.iter().enumerate() {
        let page_id = 3 + i * 3;
        let content_id = page_id + 1;
        let image_id = page_id + 2;
        // 72 pt/in at 100 DPI matches Pillow's resolution=100.0 sizing.
        let w_pt = (page.w_px as f64) * 72.0 / 100.0;
        let h_pt = (page.h_px as f64) * 72.0 / 100.0;

        let page_body = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w_pt:.2} {h_pt:.2}] \
             /Resources << /XObject << /Im0 {image_id} 0 R >> >> /Contents {content_id} 0 R >>"
        );
        write_obj(&mut pdf, &mut offsets, page_id, page_body.as_bytes());

        let stream = format!("q\n{w_pt:.2} 0 0 {h_pt:.2} 0 0 cm\n/Im0 Do\nQ\n");
        let content_body = format!(
            "<< /Length {} >>\nstream\n{}endstream",
            stream.len(),
            stream
        );
        write_obj(&mut pdf, &mut offsets, content_id, content_body.as_bytes());

        offsets.push(pdf.len());
        let img_head = format!(
            "{image_id} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} \
             /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            page.w_px,
            page.h_px,
            page.jpeg.len()
        );
        pdf.extend_from_slice(img_head.as_bytes());
        pdf.extend_from_slice(&page.jpeg);
        pdf.extend_from_slice(b"\nendstream\nendobj\n");
    }

    let xref_offset = pdf.len();
    let count = offsets.len();
    let xref_head = format!("xref\n0 {count}\n0000000000 65535 f \n");
    pdf.extend_from_slice(xref_head.as_bytes());
    for off in offsets.iter().skip(1) {
        let line = format!("{off:010} 00000 n \n");
        pdf.extend_from_slice(line.as_bytes());
    }
    let trailer = format!(
        "trailer\n<< /Size {count} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n"
    );
    pdf.extend_from_slice(trailer.as_bytes());
    Ok(pdf)
}

fn encode_and_write(
    frames: &[FramePayload],
    meta: &ImageMetadata,
    opts: &ConversionOptions,
    temp_path: &Path,
) -> Result<u64, String> {
    if frames.is_empty() {
        return Err("No frames available to encode.".into());
    }
    let quality = opts.quality.clamp(1, 100);
    let kept_meta = if opts.preserve_metadata && !opts.strip_metadata {
        Some(meta)
    } else {
        None
    };

    let bytes: Vec<u8> = match opts.output_format {
        OutputFormat::Webp => {
            if frames.len() > 1 {
                encode_webp_animated(frames, quality, kept_meta)?
            } else {
                encode_webp_static(&frames[0].image, quality, kept_meta)?
            }
        }
        OutputFormat::Jpg => encode_jpeg_bytes(&frames[0].image, quality, kept_meta)?,
        OutputFormat::Png => encode_png_bytes(&frames[0].image, quality, kept_meta)?,
        OutputFormat::Avif => {
            let mut out = Vec::new();
            let encoder = image::codecs::avif::AvifEncoder::new_with_speed_quality(&mut out, 6, quality);
            let img = &frames[0].image;
            if img.color().has_alpha() {
                let rgba = img.to_rgba8();
                encoder
                    .write_image(rgba.as_raw(), rgba.width(), rgba.height(), ExtendedColorType::Rgba8)
                    .map_err(|e| format!("AVIF encode error: {e}"))?;
            } else {
                let rgb = img.to_rgb8();
                encoder
                    .write_image(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
                    .map_err(|e| format!("AVIF encode error: {e}"))?;
            }
            out
        }
        OutputFormat::Tiff => {
            let mut out = Cursor::new(Vec::new());
            let mut encoder = TiffEncoder::new(&mut out)
                .map_err(|e| format!("TIFF init error: {e}"))?
                .with_compression(TiffCompression::Lzw);
            for frame in frames {
                if frame.image.color().has_alpha() {
                    let rgba = frame.image.to_rgba8();
                    encoder
                        .write_image::<TiffRGBA8>(rgba.width(), rgba.height(), rgba.as_raw())
                        .map_err(|e| format!("TIFF encode error: {e}"))?;
                } else {
                    let rgb = frame.image.to_rgb8();
                    encoder
                        .write_image::<TiffRGB8>(rgb.width(), rgb.height(), rgb.as_raw())
                        .map_err(|e| format!("TIFF encode error: {e}"))?;
                }
            }
            out.into_inner()
        }
        OutputFormat::Bmp => {
            let rgb = frames[0].image.to_rgb8();
            let mut out = Vec::new();
            BmpEncoder::new(&mut out)
                .encode(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
                .map_err(|e| format!("BMP encode error: {e}"))?;
            out
        }
        OutputFormat::Gif => {
            let mut out = Vec::new();
            {
                let first = &frames[0].image;
                let mut encoder = GifEncoder::new(&mut out, first.width() as u16, first.height() as u16, &[])
                    .map_err(|e| format!("GIF init error: {e}"))?;
                if frames.len() > 1 {
                    encoder
                        .set_repeat(Repeat::Infinite)
                        .map_err(|e| format!("GIF loop error: {e}"))?;
                }
                for frame in frames {
                    let mut rgba = frame.image.to_rgba8();
                    let w = rgba.width() as u16;
                    let h = rgba.height() as u16;
                    let mut gf = GifFrame::from_rgba_speed(w, h, rgba.as_mut(), 10);
                    gf.delay = ((frame.delay_ms + 5) / 10).max(1) as u16;
                    gf.dispose = frame.disposal;
                    encoder
                        .write_frame(&gf)
                        .map_err(|e| format!("GIF frame error: {e}"))?;
                }
            }
            out
        }
        OutputFormat::Ico => encode_ico_bytes(&frames[0].image)?,
        OutputFormat::Pdf => encode_pdf_bytes(frames, quality)?,
    };

    let file = File::create(temp_path).map_err(|e| format!("Failed to create output file: {e}"))?;
    let mut writer = BufWriter::new(file);
    writer
        .write_all(&bytes)
        .and_then(|_| writer.flush())
        .map_err(|e| format!("Failed to write output file: {e}"))?;
    Ok(bytes.len() as u64)
}

fn build_destination(source: &Path, stem: Option<&str>, opts: &ConversionOptions) -> PathBuf {
    let base_stem = stem.unwrap_or_else(|| {
        source
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("image")
    });
    let file_name = format!("{base_stem}.{}", opts.output_format.extension());

    if opts.replace_original {
        return source
            .parent()
            .unwrap_or(&opts.output_folder)
            .join(file_name);
    }

    let input_root = normalize_for_prefix(&opts.input_folder);
    let rel_parent = if opts.preserve_structure && opts.include_subfolders {
        source
            .strip_prefix(&input_root)
            .ok()
            .or_else(|| source.strip_prefix(&opts.input_folder).ok())
            .and_then(|rel| rel.parent())
            .map(|p| {
                // Keep only normal directory segments.
                p.components()
                    .filter(|c| matches!(c, Component::Normal(_)))
                    .collect::<PathBuf>()
            })
            .unwrap_or_default()
    } else {
        PathBuf::new()
    };

    if rel_parent.as_os_str().is_empty() {
        opts.output_folder.join(file_name)
    } else {
        opts.output_folder.join(rel_parent).join(file_name)
    }
}

fn claim_unique_destination(
    base: &PathBuf,
    stem: &str,
    ext: &str,
    claimed: &mut HashSet<String>,
    source_keys: &HashSet<String>,
) -> PathBuf {
    let mut dest = base.clone();
    let mut suffix = 2usize;
    loop {
        let key = dest.to_string_lossy().to_lowercase();
        let resolved_key = normalize_for_prefix(&dest)
            .to_string_lossy()
            .to_lowercase();
        if !claimed.contains(&key) && !source_keys.contains(&resolved_key) {
            claimed.insert(key);
            return dest;
        }
        let next_name = format!("{stem}-{suffix}.{ext}");
        dest = base.with_file_name(next_name);
        suffix += 1;
    }
}

fn write_single_file(
    source: &Path,
    destination: Option<PathBuf>,
    dynamic_pattern: Option<(&str, PatternContext, &Mutex<HashSet<String>>, &HashSet<String>)>,
    opts: &ConversionOptions,
    bg: [u8; 3],
) -> ConversionResult {
    let file_name = source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string();
    let source_meta = fs::metadata(source).ok();
    let source_bytes = source_meta.as_ref().map(|m| m.len()).unwrap_or(0);

    // Static destination fast-path skips decoding entirely when the target exists.
    // When replacing in place with the same extension (source == dest), always proceed.
    if let Some(ref dest) = destination {
        let same_file = paths_match_case_insensitive(source, dest);
        if dest.exists() && !opts.overwrite && !(opts.replace_original && same_file) {
            return ConversionResult {
                source: source.to_path_buf(),
                file_name,
                destination: Some(dest.clone()),
                success: false,
                skipped: true,
                message: "Output file already exists.".into(),
                source_bytes,
                output_bytes: 0,
            };
        }
    }

    static TMP_SEQ: AtomicUsize = AtomicUsize::new(1);
    let mut final_dest = destination;
    let mut temp_path: Option<PathBuf> = None;

    let result = (|| -> Result<Option<u64>, String> {
        let (frames, meta) = decode_source(source, opts.preserve_animation, opts.output_format)?;
        let mut prepared = Vec::with_capacity(frames.len());
        for frame in frames {
            prepared.push(prepare_frame(frame, meta.orientation, opts, bg)?);
        }

        let dest = if let Some(d) = final_dest.clone() {
            d
        } else if let Some((pattern, mut ctx, claimed_mutex, source_keys)) = dynamic_pattern {
            if let Some(first) = prepared.first() {
                ctx.width = Some(first.image.width());
                ctx.height = Some(first.image.height());
            }
            let stem = output_stem_with_context(pattern, source, ctx).map_err(|e| e.to_string())?;
            let base = build_destination(source, Some(&stem), opts);
            let mut claimed = claimed_mutex
                .lock()
                .map_err(|_| "Internal lock error.".to_string())?;
            let unique = claim_unique_destination(
                &base,
                &stem,
                opts.output_format.extension(),
                &mut claimed,
                source_keys,
            );
            drop(claimed);
            final_dest = Some(unique.clone());
            let same_file = paths_match_case_insensitive(source, &unique);
            if unique.exists() && !opts.overwrite && !(opts.replace_original && same_file) {
                return Ok(None);
            }
            unique
        } else {
            return Err("Missing destination path.".into());
        };

        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create folder: {e}"))?;
        }

        let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let temp_name = format!(
            ".pic-tmp-{}-{}.{}",
            std::process::id(),
            seq,
            opts.output_format.extension()
        );
        let tmp = dest
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(temp_name);
        temp_path = Some(tmp.clone());

        let out_size = encode_and_write(&prepared, &meta, opts, &tmp)?;
        fs::rename(&tmp, &dest).map_err(|e| format!("Failed to finalize output file: {e}"))?;
        temp_path = None;

        if opts.preserve_timestamps {
            if let Some(ref sm) = source_meta {
                if let Ok(dest_file) = File::options().write(true).open(&dest) {
                    let mut times = FileTimes::new();
                    if let Ok(accessed) = sm.accessed() {
                        times = times.set_accessed(accessed);
                    }
                    if let Ok(modified) = sm.modified() {
                        times = times.set_modified(modified);
                    }
                    let _ = dest_file.set_times(times);
                }
            }
        }

        // Delete original only after the replacement file has been written and finalized safely.
        if opts.replace_original && !paths_match_case_insensitive(source, &dest) {
            let _ = fs::remove_file(source);
        }

        Ok(Some(out_size))
    })();

    match result {
        Ok(Some(output_bytes)) => ConversionResult {
            source: source.to_path_buf(),
            file_name,
            destination: final_dest,
            success: true,
            skipped: false,
            message: if opts.replace_original {
                "Converted & replaced original.".into()
            } else if opts.strip_metadata {
                "Converted; embedded metadata removed.".into()
            } else {
                "Converted.".into()
            },
            source_bytes,
            output_bytes,
        },
        Ok(None) => ConversionResult {
            source: source.to_path_buf(),
            file_name,
            destination: final_dest,
            success: false,
            skipped: true,
            message: "Output file already exists.".into(),
            source_bytes,
            output_bytes: 0,
        },
        Err(err) => {
            if let Some(tmp) = temp_path {
                let _ = fs::remove_file(tmp);
            }
            ConversionResult {
                source: source.to_path_buf(),
                file_name,
                destination: final_dest,
                success: false,
                skipped: false,
                message: err,
                source_bytes,
                output_bytes: 0,
            }
        }
    }
}

pub fn run_batch<F>(
    opts: &ConversionOptions,
    files: &[PathBuf],
    cancel: &AtomicBool,
    on_progress: F,
) -> Vec<ConversionResult>
where
    F: Fn(usize, usize, &ConversionResult) + Send + Sync,
{
    let total = files.len();
    if total == 0 {
        return Vec::new();
    }

    let bg = match parse_hex_color(&opts.background_color) {
        Ok(rgb) => rgb,
        Err(err) => {
            return files
                .iter()
                .map(|src| ConversionResult {
                    source: src.clone(),
                    file_name: src
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or_default()
                        .to_string(),
                    destination: None,
                    success: false,
                    skipped: false,
                    message: err.clone(),
                    source_bytes: 0,
                    output_bytes: 0,
                })
                .collect();
        }
    };

    // Precompute deterministic destination paths sequentially so `{N}` and collision suffixes match order.
    // Patterns using `{W}` / `{H}` defer final naming until after orientation and resize complete.
    let ts = opts.timestamp.unwrap_or_else(DateTimeParts::now_utc);
    let mut claimed: HashSet<String> = HashSet::with_capacity(total);
    let source_keys: HashSet<String> = if opts.name_pattern.is_some() {
        files
            .iter()
            .map(|p| normalize_for_prefix(p).to_string_lossy().to_lowercase())
            .collect()
    } else {
        HashSet::new()
    };

    enum PlannedItem {
        Static { source: PathBuf, destination: PathBuf },
        Dynamic { source: PathBuf, ctx: PatternContext },
        InvalidPattern { source: PathBuf, error: String },
    }

    let mut plan = Vec::with_capacity(total);
    for (idx, source) in files.iter().enumerate() {
        let index = idx + 1;
        if let Some(ref pattern) = opts.name_pattern {
            let ctx = PatternContext {
                index,
                ts,
                out_format: opts.output_format,
                width: None,
                height: None,
            };
            if pattern_needs_dimensions(pattern) {
                match output_stem_with_context(pattern, source, ctx) {
                    Ok(_) => plan.push(PlannedItem::Dynamic {
                        source: source.clone(),
                        ctx,
                    }),
                    Err(err) => plan.push(PlannedItem::InvalidPattern {
                        source: source.clone(),
                        error: err.to_string(),
                    }),
                }
            } else {
                match output_stem_with_context(pattern, source, ctx) {
                    Ok(stem) => {
                        let base = build_destination(source, Some(&stem), opts);
                        let dest = claim_unique_destination(
                            &base,
                            &stem,
                            opts.output_format.extension(),
                            &mut claimed,
                            &source_keys,
                        );
                        plan.push(PlannedItem::Static {
                            source: source.clone(),
                            destination: dest,
                        });
                    }
                    Err(err) => {
                        plan.push(PlannedItem::InvalidPattern {
                            source: source.clone(),
                            error: err.to_string(),
                        });
                    }
                }
            }
        } else {
            let dest = build_destination(source, None, opts);
            plan.push(PlannedItem::Static {
                source: source.clone(),
                destination: dest,
            });
        }
    }

    let dynamic_claimed = Mutex::new(claimed);
    let num_threads = if opts.worker_threads > 0 {
        opts.worker_threads
    } else {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .clamp(1, 16)
    };

    let pool = ThreadPoolBuilder::new()
        .num_threads(num_threads)
        .build()
        .ok();

    let completed = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<ConversionResult>>> = Mutex::new(vec![None; total]);

    let execute = || {
        use rayon::prelude::*;
        plan.par_iter().enumerate().for_each(|(idx, item)| {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            let res = match item {
                PlannedItem::InvalidPattern { source, error } => ConversionResult {
                    source: source.clone(),
                    file_name: source
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or_default()
                        .to_string(),
                    destination: None,
                    success: false,
                    skipped: false,
                    message: error.clone(),
                    source_bytes: 0,
                    output_bytes: 0,
                },
                PlannedItem::Static {
                    source,
                    destination,
                } => write_single_file(source, Some(destination.clone()), None, opts, bg),
                PlannedItem::Dynamic { source, ctx } => write_single_file(
                    source,
                    None,
                    opts.name_pattern
                        .as_deref()
                        .map(|p| (p, *ctx, &dynamic_claimed, &source_keys)),
                    opts,
                    bg,
                ),
            };
            let count = completed.fetch_add(1, Ordering::SeqCst) + 1;
            on_progress(count, total, &res);
            if let Ok(mut guard) = results.lock() {
                guard[idx] = Some(res);
            }
        });
    };

    if let Some(pool) = pool {
        pool.install(execute);
    } else {
        execute();
    }

    results
        .into_inner()
        .unwrap_or_default()
        .into_iter()
        .flatten()
        .collect()
}

/// Probe quick metadata for preview modal without fully decoding animated frames.
#[derive(Debug, Clone, Serialize)]
pub struct ImageInspect {
    pub width: u32,
    pub height: u32,
    pub file_size: u64,
    pub format: String,
    pub animated: bool,
    pub frames: usize,
}

pub fn inspect_image(path: &Path) -> Result<ImageInspect, String> {
    let file_size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_uppercase();

    if matches!(ext.as_str(), "SVG" | "SVGZ") {
        let data = fs::read(path).map_err(|e| format!("{e}"))?;
        let tree = resvg::usvg::Tree::from_data(&data, &resvg::usvg::Options::default())
            .map_err(|e| format!("{e}"))?;
        let s = tree.size().to_int_size();
        return Ok(ImageInspect {
            width: s.width(),
            height: s.height(),
            file_size,
            format: ext,
            animated: false,
            frames: 1,
        });
    }

    if let Ok(file) = File::open(path) {
        let reader = BufReader::new(file);
        if let Ok(img_reader) = image::ImageReader::new(reader).with_guessed_format() {
            if let Ok((w, h)) = img_reader.into_dimensions() {
                let (animated, frames) = if ext == "WEBP" {
                    fs::read(path)
                        .ok()
                        .and_then(|b| WebPDecoder::new(Cursor::new(b)).ok())
                        .map(|d| (d.is_animated(), d.num_frames() as usize))
                        .unwrap_or((false, 1))
                } else if ext == "GIF" {
                    File::open(path)
                        .ok()
                        .and_then(|f| GifDecoder::new(BufReader::new(f)).ok())
                        .and_then(|d| d.into_frames().collect_frames().ok())
                        .map(|f| (f.len() > 1, f.len()))
                        .unwrap_or((false, 1))
                } else {
                    (false, 1)
                };
                return Ok(ImageInspect {
                    width: w,
                    height: h,
                    file_size,
                    format: ext,
                    animated,
                    frames,
                });
            }
        }
    }

    // Fallback to full decode (WIC for HEIC/RAW etc.).
    let (frames, _) = decode_source(path, false, OutputFormat::Png)?;
    let img = &frames[0].image;
    Ok(ImageInspect {
        width: img.width(),
        height: img.height(),
        file_size,
        format: ext,
        animated: false,
        frames: 1,
    })
}

/// Serve WebView2-native formats directly without decode/resize/re-encode for instant gallery display.
pub fn try_read_native_preview(path: &Path, max_dim: u32, file_size: u64) -> Option<(Vec<u8>, &'static str)> {
    let limit = if max_dim <= 260 { 2_500_000 } else { 12_000_000 };
    if file_size == 0 || file_size > limit {
        return None;
    }
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let mime = match ext.as_str() {
        "jpg" | "jpeg" | "jfif" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "svg" => "image/svg+xml",
        _ => return None,
    };
    fs::read(path).ok().map(|bytes| (bytes, mime))
}

/// Generate a thumbnail or preview encoded as PNG/JPEG bytes (fast resize + EXIF orientation applied).
pub fn render_preview_bytes(path: &Path, max_dim: u32) -> Result<(Vec<u8>, &'static str), String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let (oriented, is_wic_scaled) =
        if RAW_EXTENSIONS.contains(&ext.as_str()) || matches!(ext.as_str(), "heic" | "heif" | "hif") {
            (wic::decode_with_wic_scaled(path, max_dim)?, true)
        } else {
            let (mut frames, meta) = decode_source(path, false, OutputFormat::Png)?;
            let first = frames.remove(0);
            (apply_orientation(first.image, meta.orientation), false)
        };
    let src_w = oriented.width().max(1);
    let src_h = oriented.height().max(1);
    let scale = (max_dim as f64 / src_w.max(src_h) as f64).min(1.0);
    let dst_w = ((src_w as f64 * scale).round() as u32).max(1);
    let dst_h = ((src_h as f64 * scale).round() as u32).max(1);

    let resized = if is_wic_scaled || (dst_w == src_w && dst_h == src_h) {
        oriented
    } else {
        let has_alpha = oriented.color().has_alpha();
        let src = if has_alpha {
            DynamicImage::ImageRgba8(oriented.to_rgba8())
        } else {
            DynamicImage::ImageRgb8(oriented.to_rgb8())
        };
        let pt = src
            .pixel_type()
            .unwrap_or(if has_alpha { PixelType::U8x4 } else { PixelType::U8x3 });
        let mut dst = FirImage::new(dst_w, dst_h, pt);
        let mut resizer = Resizer::new();
        // Bilinear/CatmullRom is ultra-fast for thumbnail decoding on weak PCs while staying sharp.
        let alg = if max_dim <= 256 {
            ResizeAlg::Convolution(FilterType::Bilinear)
        } else {
            ResizeAlg::Convolution(FilterType::Lanczos3)
        };
        resizer
            .resize(&src, &mut dst, &ResizeOptions::new().resize_alg(alg).use_alpha(has_alpha))
            .map_err(|e| format!("{e}"))?;
        if has_alpha {
            DynamicImage::ImageRgba8(
                RgbaImage::from_raw(dst_w, dst_h, dst.into_vec())
                    .ok_or_else(|| "Preview buffer error".to_string())?,
            )
        } else {
            DynamicImage::ImageRgb8(
                image::RgbImage::from_raw(dst_w, dst_h, dst.into_vec())
                    .ok_or_else(|| "Preview buffer error".to_string())?,
            )
        }
    };

    if resized.color().has_alpha() {
        let rgba = resized.to_rgba8();
        let mut out = Vec::new();
        PngEncoder::new_with_quality(&mut out, CompressionType::Fast, PngFilterType::Sub)
            .write_image(rgba.as_raw(), rgba.width(), rgba.height(), ExtendedColorType::Rgba8)
            .map_err(|e| format!("{e}"))?;
        Ok((out, "image/png"))
    } else {
        let rgb = resized.to_rgb8();
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut out, 86)
            .encode(rgb.as_raw(), rgb.width(), rgb.height(), ExtendedColorType::Rgb8)
            .map_err(|e| format!("{e}"))?;
        Ok((out, "image/jpeg"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let uniq = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!("pic-test-{name}-{uniq}"));
            fs::create_dir_all(&path).unwrap_or_else(|e| panic!("create_dir_all({path:?}): {e}"));
            Self(path)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn basic_conversion_and_resize() {
        let temp = TempDir::new("basic");
        let source = temp.0.join("images");
        let output = temp.0.join("converted");
        fs::create_dir_all(source.join("sub")).unwrap();

        let mut transparent = RgbaImage::from_pixel(800, 600, Rgba([0, 0, 0, 0]));
        for y in 100..500 {
            for x in 100..700 {
                transparent.put_pixel(x, y, Rgba([30, 130, 230, 180]));
            }
        }
        DynamicImage::ImageRgba8(transparent)
            .save(source.join("transparent.png"))
            .unwrap();

        let photo = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
            320,
            240,
            image::Rgb([235, 180, 40]),
        ));
        photo.save(source.join("sub").join("photo.jpg")).unwrap();

        let opts = ConversionOptions {
            input_folder: source.clone(),
            output_folder: output.clone(),
            output_format: OutputFormat::Jpg,
            quality: 90,
            include_subfolders: true,
            preserve_structure: true,
            resize_enabled: true,
            max_width: Some(400),
            max_height: Some(400),
            background_color: "#FFFFFF".into(),
            ..Default::default()
        };

        let cancel = AtomicBool::new(false);
        let discovered = discover_files(&source, &output, true, &cancel);
        assert_eq!(discovered.len(), 2);
        let paths: Vec<PathBuf> = discovered.into_iter().map(|d| d.path).collect();
        let results = run_batch(&opts, &paths, &cancel, |_, _, _| {});
        assert_eq!(results.len(), 2);
        assert!(results.iter().all(|r| r.success));
        assert!(output.join("transparent.jpg").exists());
        assert!(output.join("sub").join("photo.jpg").exists());

        let converted = image::open(output.join("transparent.jpg")).unwrap();
        assert_eq!((converted.width(), converted.height()), (400, 300));
    }

    #[test]
    fn metadata_stripping_removes_exif_and_icc() {
        let temp = TempDir::new("strip");
        let source = temp.0.join("src");
        let output = temp.0.join("out");
        fs::create_dir_all(&source).unwrap();

        // Build a minimal JPEG with EXIF + ICC
        let raw_img = DynamicImage::ImageRgb8(image::RgbImage::from_pixel(64, 48, image::Rgb([90, 130, 180])));
        let mut raw_jpg = Vec::new();
        JpegEncoder::new_with_quality(&mut raw_jpg, 85)
            .encode(raw_img.to_rgb8().as_raw(), 64, 48, ExtendedColorType::Rgb8)
            .unwrap();
        let mut jpeg = Jpeg::from_bytes(Bytes::from(raw_jpg)).unwrap();
        jpeg.set_exif(Some(Bytes::from_static(b"Exif\0\0II*\0\x08\0\0\0\0\0")));
        jpeg.set_icc_profile(Some(Bytes::from_static(b"TEST_ICC")));
        let src_jpg = source.join("meta.jpg");
        jpeg.encoder().write_to(File::create(&src_jpg).unwrap()).unwrap();

        let opts = ConversionOptions {
            input_folder: source.clone(),
            output_folder: output.clone(),
            output_format: OutputFormat::Jpg,
            overwrite: true,
            preserve_metadata: true,
            strip_metadata: true,
            ..Default::default()
        };

        let cancel = AtomicBool::new(false);
        let results = run_batch(&opts, &[src_jpg], &cancel, |_, _, _| {});
        assert!(results[0].success);

        let out_bytes = fs::read(output.join("meta.jpg")).unwrap();
        let out_jpg = Jpeg::from_bytes(Bytes::from(out_bytes)).unwrap();
        assert!(out_jpg.exif().is_none());
        assert!(out_jpg.icc_profile().is_none());
    }

    #[test]
    fn output_naming_and_validation() {
        let temp = TempDir::new("names");
        let first = temp.0.join("alpha.png");
        let second = temp.0.join("beta.png");
        for f in [&first, &second] {
            DynamicImage::ImageRgb8(image::RgbImage::new(8, 8))
                .save(f)
                .unwrap();
        }
        let year = current_gregorian_year();

        let mut opts = ConversionOptions {
            input_folder: temp.0.clone(),
            output_folder: temp.0.join("out"),
            output_format: OutputFormat::Png,
            overwrite: true,
            name_pattern: Some("some_name_{Y}*progfx*{N}".into()),
            ..Default::default()
        };
        let cancel = AtomicBool::new(false);
        let results = run_batch(&opts, &[second.clone(), first.clone()], &cancel, |_, _, _| {});
        let names: Vec<String> = results
            .iter()
            .map(|r| {
                r.destination
                    .as_ref()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(
            names,
            vec![
                format!("some_name_{year}_progfx_1.png"),
                format!("some_name_{year}_progfx_2.png"),
            ]
        );

        opts.name_pattern = Some("same".into());
        let dup_results = run_batch(&opts, &[first.clone(), second.clone()], &cancel, |_, _, _| {});
        let dup_names: Vec<String> = dup_results
            .iter()
            .map(|r| {
                r.destination
                    .as_ref()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(dup_names, vec!["same.png", "same-2.png"]);

        for invalid in ["", "{unknown}", "../folder", "CON"] {
            assert!(output_stem(invalid, &first, 1, year).is_err());
        }

        // Extended placeholders including post-resize dimensions `{W}` / `{H}`.
        let sub = temp.0.join("Studio");
        fs::create_dir_all(&sub).unwrap();
        let wide = sub.join("shot.png");
        DynamicImage::ImageRgb8(image::RgbImage::new(400, 200))
            .save(&wide)
            .unwrap();
        opts.timestamp = Some(DateTimeParts {
            year: 2026,
            month: 7,
            day: 9,
            hour: 14,
            minute: 5,
            second: 8,
        });
        opts.resize_enabled = true;
        opts.max_width = Some(200);
        opts.max_height = None;
        opts.output_format = OutputFormat::Jpg;
        opts.name_pattern = Some("{folder}_{date}_{time}_{NNN}_{name}_{ext}_to_{fmt}_{W}x{H}".into());
        let ext_res = run_batch(&opts, &[wide], &cancel, |_, _, _| {});
        assert!(ext_res[0].success);
        let out_name = ext_res[0]
            .destination
            .as_ref()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        assert_eq!(out_name, "Studio_2026-07-09_14-05-08_001_shot_png_to_jpg_200x100.jpg");
    }

    #[test]
    fn animated_gif_to_webp_and_pdf_ico() {
        let temp = TempDir::new("anim");
        let src_gif = temp.0.join("anim.gif");
        {
            let f = File::create(&src_gif).unwrap();
            let mut enc = GifEncoder::new(f, 16, 16, &[]).unwrap();
            enc.set_repeat(Repeat::Infinite).unwrap();
            let mut f1 = vec![255u8; 16 * 16 * 4];
            let gf1 = GifFrame::from_rgba_speed(16, 16, &mut f1, 10);
            let mut f2 = vec![100u8; 16 * 16 * 4];
            let gf2 = GifFrame::from_rgba_speed(16, 16, &mut f2, 10);
            enc.write_frame(&gf1).unwrap();
            enc.write_frame(&gf2).unwrap();
        }

        let cancel = AtomicBool::new(false);
        let opts_webp = ConversionOptions {
            input_folder: temp.0.clone(),
            output_folder: temp.0.join("webp_out"),
            output_format: OutputFormat::Webp,
            preserve_animation: true,
            ..Default::default()
        };
        let res_webp = run_batch(&opts_webp, &[src_gif.clone()], &cancel, |_, _, _| {});
        assert!(res_webp[0].success);
        let webp_bytes = fs::read(temp.0.join("webp_out").join("anim.webp")).unwrap();
        let dec = WebPDecoder::new(Cursor::new(webp_bytes)).unwrap();
        assert!(dec.is_animated());
        assert_eq!(dec.num_frames(), 2);

        let opts_pdf = ConversionOptions {
            input_folder: temp.0.clone(),
            output_folder: temp.0.join("pdf_out"),
            output_format: OutputFormat::Pdf,
            preserve_animation: true,
            ..Default::default()
        };
        let res_pdf = run_batch(&opts_pdf, &[src_gif], &cancel, |_, _, _| {});
        assert!(res_pdf[0].success);
        let pdf_bytes = fs::read(temp.0.join("pdf_out").join("anim.pdf")).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
    }

    #[test]
    fn replace_original_safely_swaps_and_skips_conflicts() {
        let temp = TempDir::new("replace");
        let jpg_path = temp.0.join("photo.jpg");
        let webp_path = temp.0.join("photo.webp");
        DynamicImage::ImageRgb8(image::RgbImage::from_pixel(32, 24, image::Rgb([10, 120, 220])))
            .save(&jpg_path)
            .unwrap();

        let cancel = AtomicBool::new(false);
        // 1. Different extension: photo.jpg -> photo.webp deletes photo.jpg after success.
        let opts = ConversionOptions {
            input_folder: temp.0.clone(),
            output_folder: temp.0.join("unused_out"),
            output_format: OutputFormat::Webp,
            replace_original: true,
            overwrite: false,
            ..Default::default()
        };
        let r1 = run_batch(&opts, &[jpg_path.clone()], &cancel, |_, _, _| {});
        assert!(r1[0].success);
        assert!(webp_path.exists());
        assert!(!jpg_path.exists());

        // 2. Same extension: photo.webp -> photo.webp replaces in place and stays present.
        let r2 = run_batch(&opts, &[webp_path.clone()], &cancel, |_, _, _| {});
        assert!(r2[0].success);
        assert!(webp_path.exists());

        // 3. Conflict with overwrite=false: must skip and MUST preserve source file.
        DynamicImage::ImageRgb8(image::RgbImage::from_pixel(16, 16, image::Rgb([200, 50, 50])))
            .save(&jpg_path)
            .unwrap();
        let r3 = run_batch(&opts, &[jpg_path.clone()], &cancel, |_, _, _| {});
        assert!(r3[0].skipped);
        assert!(jpg_path.exists());
        assert!(webp_path.exists());
    }

    #[test]
    fn webp_libwebp_preserves_metadata_and_handles_lossless() {
        let mut rgb = image::RgbImage::new(256, 192);
        for (x, y, px) in rgb.enumerate_pixels_mut() {
            *px = image::Rgb([
                ((x * 2) % 255) as u8,
                ((y * 3) % 255) as u8,
                (((x ^ y) * 5) % 255) as u8,
            ]);
        }
        let img = DynamicImage::ImageRgb8(rgb);
        let meta = ImageMetadata {
            orientation: 1,
            icc: Some(b"TEST_ICC_PROFILE".to_vec()),
            exif: Some(b"Exif\0\0II*\0\x08\0\0\0\0\0".to_vec()),
            xmp: Some(b"<x:xmpmeta/>".to_vec()),
        };

        let lossy_with_meta = encode_webp_static(&img, 90, Some(&meta)).unwrap();
        let parsed = WebP::from_bytes(Bytes::from(lossy_with_meta.clone())).unwrap();
        assert!(parsed.has_chunk(*b"VP8 "));
        assert!(parsed.has_chunk(*b"ICCP"));
        assert!(parsed.has_chunk(*b"EXIF"));
        assert!(parsed.has_chunk(*b"XMP "));

        let lossless = encode_webp_static(&img, 100, Some(&meta)).unwrap();
        let parsed_lossless = WebP::from_bytes(Bytes::from(lossless)).unwrap();
        assert!(parsed_lossless.has_chunk(*b"VP8L"));
        assert!(parsed_lossless.has_chunk(*b"EXIF"));

        let decoded = image::load_from_memory(&lossy_with_meta).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (256, 192));
    }
}
