#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod context_menu;
mod converter;
mod settings;
mod thumbnails;
mod updater;
mod wic;

use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::env;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use converter::{
    detect_capabilities, discover_files, inspect_image, is_supported_extension, run_batch,
    ConversionOptions, OutputFormat, APP_NAME, APP_VERSION,
};
use serde::Deserialize;
use serde_json::{json, Value};
use settings::{load_settings, save_settings, AppSettings};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::{Icon, ProgressBarState, ProgressState, ResizeDirection, WindowBuilder};
use thumbnails::ThumbnailService;
use wry::http::{header, Response};
use wry::{DragDropEvent, WebContext, WebViewBuilder};

const DEFAULT_WINDOW_WIDTH: f64 = 860.0;
const DEFAULT_WINDOW_HEIGHT: f64 = 560.0;

fn webview_data_dir() -> PathBuf {
    // Program Files is read-only for standard users; keep WebView2 profile in LocalAppData.
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("APPDATA").map(PathBuf::from))
        .unwrap_or_else(env::temp_dir);
    let dir = base.join("ProImageConverter").join("WebView2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

// Embed UI assets and Vazirmatn fonts directly in the executable for instant offline startup.
const HTML_INDEX: &[u8] = include_bytes!("ui/index.html");
const HTML_QUICK: &[u8] = include_bytes!("ui/quick.html");
const CSS_STYLE: &[u8] = include_bytes!("ui/style.css");
const JS_APP: &[u8] = include_bytes!("ui/app.js");
const ICON_PNG: &[u8] = include_bytes!("../assets/app_icon.png");
const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Regular.ttf");
const FONT_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Medium.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/Vazirmatn-Bold.ttf");

#[derive(Debug)]
enum UserEvent {
    JsEvent(Value),
    Ipc(String),
    ProgressBar { state: ProgressState, progress: Option<u64> },
    ExitAfterUpdate,
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(flatten)]
    data: Value,
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query(query: Option<&str>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Some(q) = query else { return map };
    for pair in q.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            map.insert(percent_decode(k), percent_decode(v));
        }
    }
    map
}

fn load_window_icon() -> Option<Icon> {
    let img = image::load_from_memory(ICON_PNG).ok()?.into_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn parse_geometry(raw: &str) -> Option<(u32, u32, i32, i32)> {
    let (size_part, pos_part) = raw.split_once('+')?;
    let (w_s, h_s) = size_part.split_once('x')?;
    let (x_s, y_s) = pos_part.split_once('+')?;
    let w: u32 = w_s.parse().ok()?;
    let h: u32 = h_s.parse().ok()?;
    let x: i32 = x_s.parse().ok()?;
    let y: i32 = y_s.parse().ok()?;
    if (600..=7680).contains(&w) && (440..=4320).contains(&h) && (-4000..=10000).contains(&x) && (-4000..=10000).contains(&y) {
        Some((w, h, x, y))
    } else {
        None
    }
}

fn parse_resize_direction(dir: &str) -> Option<ResizeDirection> {
    match dir {
        "North" => Some(ResizeDirection::North),
        "South" => Some(ResizeDirection::South),
        "East" => Some(ResizeDirection::East),
        "West" => Some(ResizeDirection::West),
        "NorthEast" => Some(ResizeDirection::NorthEast),
        "NorthWest" => Some(ResizeDirection::NorthWest),
        "SouthEast" => Some(ResizeDirection::SouthEast),
        "SouthWest" => Some(ResizeDirection::SouthWest),
        _ => None,
    }
}

fn open_in_shell(target: &str) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer.exe").arg(target).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg(target).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = Command::new("xdg-open").arg(target).spawn();
    }
}

fn apply_windows_polish(window: &tao::window::Window) {
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowExtWindows;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        };
        use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;

        unsafe {
            let _ = SetCurrentProcessExplicitAppUserModelID(windows::core::w!(
                "ProImageConverter.Desktop.2"
            ));
            let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
            let round = DWMWCP_ROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                &round as *const _ as *const _,
                std::mem::size_of_val(&round) as u32,
            );
        }
    }
    let _ = window;
}

fn static_response(bytes: &'static [u8], mime: &str) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(200)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Cow::Borrowed(bytes))
        .expect("static response")
}

fn error_response(status: u16, msg: &str) -> Response<Cow<'static, [u8]>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Cow::Owned(msg.as_bytes().to_vec()))
        .expect("error response")
}

fn emit(proxy: &EventLoopProxy<UserEvent>, payload: Value) {
    let _ = proxy.send_event(UserEvent::JsEvent(payload));
}

fn emit_files_scan(
    proxy: EventLoopProxy<UserEvent>,
    thumbs: Arc<ThumbnailService>,
    generation: u64,
    input_folder: PathBuf,
    output_folder: PathBuf,
    include_subfolders: bool,
    cancel: Arc<AtomicBool>,
) {
    thread::spawn(move || {
        let files = discover_files(&input_folder, &output_folder, include_subfolders, &cancel);
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        thumbs.set_allowed_paths(files.iter().map(|f| f.path.clone()));
        emit(
            &proxy,
            json!({
                "type": "scan_done",
                "generation": generation,
                "dropped": false,
                "files": files,
                "error": Value::Null
            }),
        );
    });
}

fn files_signature(files: &[converter::DiscoveredFile]) -> u64 {
    let mut items: Vec<(&str, u64, u128)> = files
        .iter()
        .map(|f| (f.path.to_str().unwrap_or_default(), f.size, f.modified_ns))
        .collect();
    items.sort_unstable();
    let mut hasher = DefaultHasher::new();
    items.hash(&mut hasher);
    hasher.finish()
}

fn spawn_folder_watcher(
    proxy: EventLoopProxy<UserEvent>,
    thumbs: Arc<ThumbnailService>,
    settings_state: Arc<Mutex<AppSettings>>,
    run_active: Arc<AtomicBool>,
    dropped_mode: Arc<AtomicBool>,
) {
    thread::spawn(move || {
        let mut last_key: Option<(String, String, bool)> = None;
        let mut last_sig: Option<u64> = None;
        let no_cancel = AtomicBool::new(false);

        loop {
            let sleep_ms = if run_active.load(Ordering::Relaxed) || dropped_mode.load(Ordering::Relaxed) {
                1500
            } else {
                let (input, output, include_sub) = match settings_state.lock() {
                    Ok(s) => (s.input_folder.clone(), s.output_folder.clone(), s.include_subfolders),
                    Err(_) => {
                        thread::sleep(Duration::from_millis(1500));
                        continue;
                    }
                };
                if input.trim().is_empty() || !Path::new(&input).is_dir() {
                    last_key = None;
                    last_sig = None;
                    1500
                } else {
                    let key = (input.clone(), output.clone(), include_sub);
                    let started = Instant::now();
                    let files = discover_files(Path::new(&input), Path::new(&output), include_sub, &no_cancel);
                    let scan_ms = started.elapsed().as_millis() as u64;
                    let sig = files_signature(&files);

                    if !run_active.load(Ordering::Relaxed) && !dropped_mode.load(Ordering::Relaxed) {
                        if last_key.as_ref() != Some(&key) {
                            last_key = Some(key);
                            last_sig = Some(sig);
                        } else if last_sig != Some(sig) {
                            // Verify settings didn't change mid-scan before pushing auto-refresh.
                            let still_same = settings_state
                                .lock()
                                .map(|s| s.input_folder == input && s.output_folder == output && s.include_subfolders == include_sub)
                                .unwrap_or(false);
                            if still_same {
                                last_sig = Some(sig);
                                thumbs.set_allowed_paths(files.iter().map(|f| f.path.clone()));
                                emit(
                                    &proxy,
                                    json!({
                                        "type": "scan_done",
                                        "generation": 0,
                                        "dropped": false,
                                        "auto": true,
                                        "files": files,
                                        "error": Value::Null
                                    }),
                                );
                            }
                        }
                    }
                    // Back off gracefully on very large or slow network folders.
                    (scan_ms.saturating_mul(10)).clamp(1500, 10000)
                }
            };
            thread::sleep(Duration::from_millis(sleep_ms));
        }
    });
}

fn handle_dropped_paths(
    paths: Vec<PathBuf>,
    proxy: EventLoopProxy<UserEvent>,
    thumbs: Arc<ThumbnailService>,
    include_subfolders: bool,
    run_active: &Arc<AtomicBool>,
    dropped_mode: &Arc<AtomicBool>,
) {
    if run_active.load(Ordering::Relaxed) || paths.is_empty() {
        return;
    }

    let dropped_flag = Arc::clone(dropped_mode);
    thread::spawn(move || {
        // If a single directory was dropped, load it as the input folder.
        if paths.len() == 1 && paths[0].is_dir() {
            let folder = paths[0].clone();
            let output = folder.join("converted_images");
            let dummy_cancel = AtomicBool::new(false);
            let files = discover_files(&folder, &output, include_subfolders, &dummy_cancel);
            dropped_flag.store(false, Ordering::Relaxed);
            thumbs.set_allowed_paths(files.iter().map(|f| f.path.clone()));
            emit(&proxy, json!({ "type": "folder_picked", "kind": "input", "path": folder }));
            emit(
                &proxy,
                json!({
                    "type": "scan_done",
                    "generation": 0,
                    "dropped": false,
                    "files": files,
                    "error": Value::Null
                }),
            );
            return;
        }

        // Collect supported files (expanding dropped folders if mixed).
        let dummy_cancel = AtomicBool::new(false);
        let mut discovered = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for p in paths {
            if p.is_dir() {
                for f in discover_files(&p, Path::new("__nonexistent__"), include_subfolders, &dummy_cancel) {
                    if seen.insert(f.path.clone()) {
                        discovered.push(f);
                    }
                }
            } else if p.is_file() && is_supported_extension(&p) && seen.insert(p.clone()) {
                let meta = std::fs::metadata(&p).ok();
                let modified_ns = meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_nanos())
                    .unwrap_or(0);
                let name = p
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default()
                    .to_string();
                discovered.push(converter::DiscoveredFile {
                    path: p,
                    name,
                    size: meta.map(|m| m.len()).unwrap_or(0),
                    modified_ns,
                });
            }
        }

        if discovered.is_empty() {
            return;
        }
        dropped_flag.store(true, Ordering::Relaxed);
        thumbs.set_allowed_paths(discovered.iter().map(|f| f.path.clone()));
        emit(
            &proxy,
            json!({
                "type": "scan_done",
                "generation": 0,
                "dropped": true,
                "files": discovered,
                "error": Value::Null
            }),
        );
    });
}

fn capture_geometry(window: &tao::window::Window) -> Option<String> {
    if window.is_maximized() || window.is_minimized() {
        return None;
    }
    let scale = window.scale_factor().max(1.0);
    let inner = window.inner_size().to_logical::<u32>(scale);
    if inner.width < 600 || inner.height < 440 {
        return None;
    }
    let pos = window.outer_position().ok()?.to_logical::<i32>(scale);
    Some(format!("{}x{}+{}+{}", inner.width, inner.height, pos.x, pos.y))
}

#[cfg(windows)]
fn set_window_client_size_exact(window: &tao::window::Window, target_w: i32, target_h: i32) {
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetWindowRect, SetWindowPos, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER,
    };
    unsafe {
        let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
        let (mut wr, mut cr) = (RECT::default(), RECT::default());
        if GetWindowRect(hwnd, &mut wr).is_ok() && GetClientRect(hwnd, &mut cr).is_ok() {
            let border_w = (wr.right - wr.left) - (cr.right - cr.left);
            let border_h = (wr.bottom - wr.top) - (cr.bottom - cr.top);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                target_w + border_w,
                target_h + border_h,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

fn center_window(window: &tao::window::Window, width: f64, height: f64) {
    #[cfg(windows)]
    let cursor_pt = {
        use windows::Win32::Foundation::POINT;
        use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let mut pt = POINT::default();
        if unsafe { GetCursorPos(&mut pt) }.is_ok() {
            Some((pt.x, pt.y))
        } else {
            None
        }
    };
    #[cfg(not(windows))]
    let cursor_pt: Option<(i32, i32)> = None;

    let monitor = cursor_pt
        .and_then(|(cx, cy)| {
            window.available_monitors().find(|m| {
                let p = m.position();
                let s = m.size();
                cx >= p.x && cx < p.x + s.width as i32 && cy >= p.y && cy < p.y + s.height as i32
            })
        })
        .or_else(|| window.current_monitor())
        .or_else(|| window.primary_monitor());

    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor().max(1.0);
        let m_pos = monitor.position().to_logical::<f64>(scale);
        let m_size = monitor.size().to_logical::<f64>(scale);
        let x = m_pos.x + ((m_size.width - width) / 2.0).max(0.0);
        let y = m_pos.y + ((m_size.height - height) / 2.0).max(0.0);
        window.set_outer_position(LogicalPosition::new(x, y));
        #[cfg(windows)]
        set_window_client_size_exact(
            window,
            (width * scale).round() as i32,
            (height * scale).round() as i32,
        );
    }
}

fn parse_dim(raw: &str) -> Option<u32> {
    raw.trim().parse::<u32>().ok().filter(|&n| n > 0)
}

fn build_quick_options(files: &[PathBuf], settings: &AppSettings) -> (ConversionOptions, Vec<String>) {
    let output_format = OutputFormat::from_str_lossy(&settings.output_format).unwrap_or(OutputFormat::Webp);
    let resize_enabled = settings.resize_enabled;
    let max_width = parse_dim(&settings.max_width);
    let max_height = parse_dim(&settings.max_height);

    let first_parent = files
        .first()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let output_folder = if settings.replace_original {
        first_parent.clone()
    } else {
        first_parent.join("converted_images")
    };

    let mut summary = vec![output_format.as_str().to_string()];
    if matches!(output_format, OutputFormat::Jpg | OutputFormat::Webp | OutputFormat::Avif | OutputFormat::Png) {
        summary.push(format!("Q{}", settings.quality.clamp(1, 100)));
    }
    if resize_enabled {
        match (max_width, max_height) {
            (Some(w), Some(h)) => summary.push(format!("{w}×{h}")),
            (Some(w), None) => summary.push(format!("{w}w")),
            (None, Some(h)) => summary.push(format!("{h}h")),
            (None, None) => {}
        }
    }
    if settings.replace_original {
        summary.push("Replace".into());
    }

    let opts = ConversionOptions {
        input_folder: first_parent,
        output_folder,
        output_format,
        quality: settings.quality.clamp(1, 100),
        include_subfolders: false,
        preserve_structure: false,
        overwrite: settings.overwrite,
        replace_original: settings.replace_original,
        preserve_metadata: !settings.strip_metadata,
        strip_metadata: settings.strip_metadata,
        preserve_timestamps: settings.preserve_timestamps,
        preserve_animation: settings.preserve_animation,
        resize_enabled,
        max_width,
        max_height,
        allow_upscale: settings.allow_upscale,
        background_color: settings.background_color.clone(),
        name_pattern: None,
        timestamp: Some(converter::DateTimeParts::now_utc()),
        worker_threads: settings.worker_threads,
    };

    (opts, summary)
}

fn run_quick_mode(files: Vec<PathBuf>, settings: AppSettings) {
    // Explorer evaluates AppliesTo on the primary item in mixed selections, so drop non-images here.
    let files: Vec<PathBuf> = files.into_iter().filter(|p| is_supported_extension(p)).collect();
    if files.is_empty() {
        return;
    }
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let width = 480.0;
    let height = 310.0;
    let mut builder = WindowBuilder::new()
        .with_title(APP_NAME)
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true)
        .with_inner_size(LogicalSize::new(width, height))
        .with_window_icon(load_window_icon());

    #[cfg(windows)]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        builder = builder.with_undecorated_shadow(true);
    }

    let window = builder.build(&event_loop).expect("Failed to create quick window");
    center_window(&window, width, height);
    apply_windows_polish(&window);

    let ipc_proxy = proxy.clone();
    let mut web_context = WebContext::new(Some(webview_data_dir()));
    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_asynchronous_custom_protocol("app".into(), move |_id, request, responder| {
            match request.uri().path() {
                "/quick.html" => responder.respond(static_response(HTML_QUICK, "text/html; charset=utf-8")),
                "/app_icon.png" => responder.respond(static_response(ICON_PNG, "image/png")),
                "/fonts/Vazirmatn-Regular.ttf" => responder.respond(static_response(FONT_REGULAR, "font/ttf")),
                "/fonts/Vazirmatn-Bold.ttf" => responder.respond(static_response(FONT_BOLD, "font/ttf")),
                _ => responder.respond(error_response(404, "Not found")),
            }
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.into_body()));
        })
        .with_devtools(cfg!(debug_assertions))
        .with_url("http://app.localhost/quick.html")
        .build(&window)
        .expect("Failed to create quick WebView2");

    let (conv_opts, summary_tags) = build_quick_options(&files, &settings);
    let out_folder_str = conv_opts.output_folder.to_string_lossy().into_owned();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let mut started = false;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                cancel_flag.store(true, Ordering::Relaxed);
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::JsEvent(payload)) => {
                if let Ok(json_str) = serde_json::to_string(&payload) {
                    let script = format!("window.__PIC_ON_EVENT__&&window.__PIC_ON_EVENT__({json_str});");
                    let _ = webview.evaluate_script(&script);
                }
            }
            Event::UserEvent(UserEvent::Ipc(body)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&body) else {
                    return;
                };
                match msg.cmd.as_str() {
                    "ready" if !started => {
                        started = true;
                        emit(
                            &proxy,
                            json!({
                                "type": "quick_init",
                                "theme": settings.theme,
                                "language": settings.language,
                                "tags": summary_tags,
                                "total": files.len(),
                                "outputFolder": out_folder_str
                            }),
                        );
                        let p_clone = proxy.clone();
                        let opts_clone = conv_opts.clone();
                        let files_clone = files.clone();
                        let cancel_clone = Arc::clone(&cancel_flag);
                        thread::spawn(move || {
                            struct Agg {
                                success: usize,
                                skipped: usize,
                                errors: usize,
                                src_bytes: u64,
                                out_bytes: u64,
                                error_lines: Vec<String>,
                                last_emit: Instant,
                            }
                            let agg = Mutex::new(Agg {
                                success: 0,
                                skipped: 0,
                                errors: 0,
                                src_bytes: 0,
                                out_bytes: 0,
                                error_lines: Vec::new(),
                                last_emit: Instant::now() - Duration::from_secs(1),
                            });
                            let started = Instant::now();
                            let total = files_clone.len();
                            let _ = run_batch(&opts_clone, &files_clone, &cancel_clone, |index, batch_total, res| {
                                let mut a = agg.lock().unwrap();
                                if res.success {
                                    a.success += 1;
                                    a.src_bytes += res.source_bytes;
                                    a.out_bytes += res.output_bytes;
                                } else if res.skipped {
                                    a.skipped += 1;
                                } else {
                                    a.errors += 1;
                                    a.error_lines.push(format!("{} — {}", res.file_name, res.message));
                                }
                                if index == batch_total || a.last_emit.elapsed() >= Duration::from_millis(50) {
                                    emit(
                                        &p_clone,
                                        json!({
                                            "type": "batch_progress",
                                            "index": index,
                                            "total": batch_total,
                                            "latest": res
                                        }),
                                    );
                                    a.last_emit = Instant::now();
                                }
                            });
                            let a = agg.lock().unwrap();
                            emit(
                                &p_clone,
                                json!({
                                    "type": "batch_done",
                                    "total": total,
                                    "success": a.success,
                                    "skipped": a.skipped,
                                    "errors": a.errors,
                                    "sourceBytes": a.src_bytes,
                                    "outputBytes": a.out_bytes,
                                    "elapsedSec": started.elapsed().as_secs_f64(),
                                    "errorLines": a.error_lines,
                                    "replaceOriginal": opts_clone.replace_original
                                }),
                            );
                        });
                    }
                    "fit_popup" => {
                        let css_h = msg.data.get("cssHeight").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        let needed = msg.data.get("neededCssHeight").and_then(|v| v.as_f64()).unwrap_or(0.0);
                        if css_h > 0.0 && needed > 0.0 {
                            let phys = window.inner_size();
                            let ratio = (phys.height as f64 / css_h).clamp(0.5, 4.0);
                            let target_h = (needed * ratio).ceil() as i32;
                            if target_h > phys.height as i32 {
                                #[cfg(windows)]
                                set_window_client_size_exact(&window, phys.width as i32, target_h);
                                #[cfg(not(windows))]
                                window.set_inner_size(tao::dpi::PhysicalSize::new(phys.width, target_h as u32));
                            }
                        }
                    }
                    "drag_window" => {
                        let _ = window.drag_window();
                    }
                    "open_output" => {
                        if let Some(p) = msg.data.get("path").and_then(|v| v.as_str()) {
                            let trimmed = p.trim();
                            if !trimmed.is_empty() {
                                let _ = std::fs::create_dir_all(PathBuf::from(trimmed));
                                open_in_shell(trimmed);
                            }
                        }
                    }
                    "close" => {
                        cancel_flag.store(true, Ordering::Relaxed);
                        *control_flow = ControlFlow::Exit;
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    });
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(flag) = args.first().map(String::as_str) {
        match flag {
            "--register-context-menu" => {
                let code = env::current_exe()
                    .map_err(|e| e.to_string())
                    .and_then(|exe| context_menu::register(&exe))
                    .map(|_| 0)
                    .unwrap_or(1);
                std::process::exit(code);
            }
            "--unregister-context-menu" => {
                let code = context_menu::unregister().map(|_| 0).unwrap_or(1);
                std::process::exit(code);
            }
            "--com-drop-target" => {
                let batch = context_menu::receive_drop_target_files();
                if !batch.is_empty() {
                    run_quick_mode(batch, load_settings());
                }
                return;
            }
            "--quick-convert" => {
                let files: Vec<PathBuf> = args[1..].iter().map(PathBuf::from).collect();
                if files.is_empty() {
                    return;
                }
                if let Some(batch) = context_menu::coordinate_quick_batch("convert", files) {
                    run_quick_mode(batch, load_settings());
                }
                return;
            }
            _ => {}
        }
    }

    updater::cleanup_old_binary();
    if let Ok(exe) = env::current_exe() {
        context_menu::upgrade_if_legacy(&exe);
    }

    let mut settings = load_settings();
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut builder = WindowBuilder::new()
        .with_title(format!("{APP_NAME} {APP_VERSION}"))
        .with_decorations(false)
        .with_inner_size(LogicalSize::new(DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT))
        .with_min_inner_size(LogicalSize::new(640.0, 460.0))
        .with_window_icon(load_window_icon());

    #[cfg(windows)]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        builder = builder.with_undecorated_shadow(true);
    }

    let had_saved_geometry = if let Some((w, h, x, y)) = parse_geometry(&settings.window_geometry) {
        builder = builder
            .with_inner_size(LogicalSize::new(w as f64, h as f64))
            .with_position(LogicalPosition::new(x as f64, y as f64));
        true
    } else {
        false
    };

    let window = builder.build(&event_loop).expect("Failed to create window");
    if !had_saved_geometry {
        center_window(&window, DEFAULT_WINDOW_WIDTH, DEFAULT_WINDOW_HEIGHT);
    }
    apply_windows_polish(&window);

    let thumbs = Arc::new(ThumbnailService::new());
    let thumbs_for_proto = Arc::clone(&thumbs);
    let run_active = Arc::new(AtomicBool::new(false));
    let dropped_mode = Arc::new(AtomicBool::new(false));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let scan_gen = Arc::new(AtomicU64::new(0));
    let settings_state = Arc::new(Mutex::new(settings.clone()));

    let ipc_proxy = proxy.clone();
    let dnd_proxy = proxy.clone();
    let dnd_thumbs = Arc::clone(&thumbs);
    let dnd_run_active = Arc::clone(&run_active);
    let dnd_dropped_mode = Arc::clone(&dropped_mode);
    let dnd_settings = Arc::clone(&settings_state);

    let mut web_context = WebContext::new(Some(webview_data_dir()));
    let webview_builder = WebViewBuilder::with_web_context(&mut web_context)
        .with_asynchronous_custom_protocol("app".into(), move |_id, request, responder| {
            let uri = request.uri();
            let path = uri.path();
            match path {
                "/" | "/index.html" => responder.respond(static_response(HTML_INDEX, "text/html; charset=utf-8")),
                "/quick.html" => responder.respond(static_response(HTML_QUICK, "text/html; charset=utf-8")),
                "/style.css" => responder.respond(static_response(CSS_STYLE, "text/css; charset=utf-8")),
                "/app.js" => responder.respond(static_response(JS_APP, "application/javascript; charset=utf-8")),
                "/app_icon.png" => responder.respond(static_response(ICON_PNG, "image/png")),
                "/fonts/Vazirmatn-Regular.ttf" => responder.respond(static_response(FONT_REGULAR, "font/ttf")),
                "/fonts/Vazirmatn-Medium.ttf" => responder.respond(static_response(FONT_MEDIUM, "font/ttf")),
                "/fonts/Vazirmatn-Bold.ttf" => responder.respond(static_response(FONT_BOLD, "font/ttf")),
                "/thumb" => {
                    let params = parse_query(uri.query());
                    let Some(raw_path) = params.get("path") else {
                        responder.respond(error_response(400, "Missing path"));
                        return;
                    };
                    let max_dim = params
                        .get("size")
                        .and_then(|s| s.parse::<u32>().ok())
                        .unwrap_or(220);
                    let target = PathBuf::from(raw_path);
                    let thumbs_clone = Arc::clone(&thumbs_for_proto);
                    // Offload thumbnail decode/resize onto rayon so WebView stays completely fluid.
                    rayon::spawn(move || match thumbs_clone.get_or_render(&target, max_dim) {
                        Ok((bytes, mime)) => {
                            let resp = Response::builder()
                                .status(200)
                                .header(header::CONTENT_TYPE, mime)
                                .header(header::CACHE_CONTROL, "max-age=3600")
                                .body(Cow::Owned(bytes))
                                .expect("thumb response");
                            responder.respond(resp);
                        }
                        Err(err) => responder.respond(error_response(404, &err)),
                    });
                }
                _ => responder.respond(error_response(404, "Not found")),
            }
        })
        .with_ipc_handler(move |req| {
            let _ = ipc_proxy.send_event(UserEvent::Ipc(req.into_body()));
        })
        .with_drag_drop_handler(move |ev| match ev {
            DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => {
                emit(&dnd_proxy, json!({ "type": "drag_state", "active": true }));
                true
            }
            DragDropEvent::Leave => {
                emit(&dnd_proxy, json!({ "type": "drag_state", "active": false }));
                true
            }
            DragDropEvent::Drop { paths, .. } => {
                emit(&dnd_proxy, json!({ "type": "drag_state", "active": false }));
                let include_sub = dnd_settings
                    .lock()
                    .map(|s| s.include_subfolders)
                    .unwrap_or(true);
                handle_dropped_paths(
                    paths,
                    dnd_proxy.clone(),
                    Arc::clone(&dnd_thumbs),
                    include_sub,
                    &dnd_run_active,
                    &dnd_dropped_mode,
                );
                true
            }
            _ => false,
        })
        .with_clipboard(true)
        .with_devtools(cfg!(debug_assertions))
        .with_url("http://app.localhost/index.html");

    let webview = webview_builder
        .build(&window)
        .expect("Failed to create WebView2 instance");

    let default_input = env::current_dir()
        .map(|d| d.join("images").to_string_lossy().into_owned())
        .unwrap_or_default();
    let default_output = env::current_dir()
        .map(|d| d.join("converted_images").to_string_lossy().into_owned())
        .unwrap_or_default();

    let mut last_maximized = window.is_maximized();
    let mut last_normal_geometry = capture_geometry(&window);
    let mut active_scan_cancel = Arc::new(AtomicBool::new(false));
    let mut update_check_started = false;

    spawn_folder_watcher(
        proxy.clone(),
        Arc::clone(&thumbs),
        Arc::clone(&settings_state),
        Arc::clone(&run_active),
        Arc::clone(&dropped_mode),
    );

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event: win_event, .. } => match win_event {
                WindowEvent::CloseRequested => {
                    if run_active.load(Ordering::Relaxed) {
                        emit(&proxy, json!({ "type": "request_close_confirm" }));
                    } else {
                        persist_geometry(&window, last_normal_geometry.as_deref(), &mut settings, &settings_state);
                        *control_flow = ControlFlow::Exit;
                    }
                }
                WindowEvent::Resized(_) => {
                    let is_max = window.is_maximized();
                    if is_max != last_maximized {
                        last_maximized = is_max;
                        emit(&proxy, json!({ "type": "window_state", "maximized": is_max }));
                    }
                    if let Some(geo) = capture_geometry(&window) {
                        last_normal_geometry = Some(geo);
                    }
                }
                WindowEvent::Moved(_) => {
                    if let Some(geo) = capture_geometry(&window) {
                        last_normal_geometry = Some(geo);
                    }
                }
                _ => {}
            },

            Event::UserEvent(UserEvent::ProgressBar { state, progress }) => {
                window.set_progress_bar(ProgressBarState {
                    state: Some(state),
                    progress,
                    desktop_filename: None,
                });
            }

            Event::UserEvent(UserEvent::ExitAfterUpdate) => {
                persist_geometry(&window, last_normal_geometry.as_deref(), &mut settings, &settings_state);
                *control_flow = ControlFlow::Exit;
            }

            Event::UserEvent(UserEvent::JsEvent(payload)) => {
                if let Ok(json_str) = serde_json::to_string(&payload) {
                    let script = format!("window.__PIC_ON_EVENT__&&window.__PIC_ON_EVENT__({json_str});");
                    let _ = webview.evaluate_script(&script);
                }
            }

            Event::UserEvent(UserEvent::Ipc(body)) => {
                let Ok(msg) = serde_json::from_str::<IpcMessage>(&body) else {
                    return;
                };
                match msg.cmd.as_str() {
                    "ready" => {
                        let caps = detect_capabilities();
                        let mut cur_settings = settings_state
                            .lock()
                            .map(|s| s.clone())
                            .unwrap_or_else(|_| settings.clone());
                        cur_settings.context_menu_enabled = context_menu::is_registered();
                        let auto_check = cur_settings.check_updates_on_start;
                        emit(
                            &proxy,
                            json!({
                                "type": "init",
                                "version": APP_VERSION,
                                "settings": cur_settings,
                                "capabilities": caps,
                                "isMaximized": window.is_maximized(),
                                "defaultInput": default_input,
                                "defaultOutput": default_output
                            }),
                        );
                        if auto_check && !update_check_started {
                            update_check_started = true;
                            spawn_update_check(proxy.clone(), false);
                        }
                    }

                    "drag_window" => {
                        let _ = window.drag_window();
                    }

                    "drag_resize" => {
                        if let Some(dir) = msg
                            .data
                            .get("dir")
                            .and_then(|v| v.as_str())
                            .and_then(parse_resize_direction)
                        {
                            let _ = window.drag_resize_window(dir);
                        }
                    }

                    "minimize" => window.set_minimized(true),

                    "toggle_maximize" => {
                        let next = !window.is_maximized();
                        window.set_maximized(next);
                        last_maximized = next;
                        emit(&proxy, json!({ "type": "window_state", "maximized": next }));
                    }

                    "close" => {
                        let force = msg
                            .data
                            .get("force")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        if !force && run_active.load(Ordering::Relaxed) {
                            emit(&proxy, json!({ "type": "request_close_confirm" }));
                        } else {
                            cancel_flag.store(true, Ordering::Relaxed);
                            persist_geometry(&window, last_normal_geometry.as_deref(), &mut settings, &settings_state);
                            *control_flow = ControlFlow::Exit;
                        }
                    }

                    "save_settings" => {
                        if let Some(raw) = msg.data.get("settings") {
                            if let Ok(mut parsed) = serde_json::from_value::<AppSettings>(raw.clone()) {
                                parsed.normalize();
                                settings = parsed.clone();
                                if let Ok(mut guard) = settings_state.lock() {
                                    *guard = parsed.clone();
                                }
                                let _ = save_settings(&parsed);
                            }
                        }
                    }

                    "set_context_menu" => {
                        let want = msg
                            .data
                            .get("enabled")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let res = if want {
                            env::current_exe()
                                .map_err(|e| format!("Cannot locate EXE: {e}"))
                                .and_then(|exe| context_menu::register(&exe))
                        } else {
                            context_menu::unregister()
                        };
                        let actual = context_menu::is_registered();
                        settings.context_menu_enabled = actual;
                        if let Ok(mut guard) = settings_state.lock() {
                            guard.context_menu_enabled = actual;
                        }
                        let _ = save_settings(&settings);
                        emit(
                            &proxy,
                            json!({
                                "type": "context_menu_state",
                                "enabled": actual,
                                "error": res.err()
                            }),
                        );
                    }

                    "pick_folder" => {
                        let kind = msg
                            .data
                            .get("kind")
                            .and_then(|v| v.as_str())
                            .unwrap_or("input")
                            .to_string();
                        let current = msg
                            .data
                            .get("current")
                            .and_then(|v| v.as_str())
                            .map(PathBuf::from);
                        let p_clone = proxy.clone();
                        thread::spawn(move || {
                            let mut dlg = rfd::FileDialog::new();
                            if let Some(dir) = current.filter(|d| d.is_dir()) {
                                dlg = dlg.set_directory(dir);
                            }
                            if let Some(picked) = dlg.pick_folder() {
                                emit(
                                    &p_clone,
                                    json!({
                                        "type": "folder_picked",
                                        "kind": kind,
                                        "path": picked.to_string_lossy().into_owned()
                                    }),
                                );
                            }
                        });
                    }

                    "open_output" => {
                        if let Some(p) = msg.data.get("path").and_then(|v| v.as_str()) {
                            let trimmed = p.trim();
                            if !trimmed.is_empty() {
                                let path = PathBuf::from(trimmed);
                                let _ = std::fs::create_dir_all(&path);
                                open_in_shell(trimmed);
                            }
                        }
                    }

                    "open_url" => {
                        if let Some(url) = msg.data.get("url").and_then(|v| v.as_str()) {
                            if url.starts_with("https://") {
                                open_in_shell(url);
                            }
                        }
                    }

                    "scan" => {
                        if run_active.load(Ordering::Relaxed) {
                            return;
                        }
                        let input = msg
                            .data
                            .get("inputFolder")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default();
                        let output = msg
                            .data
                            .get("outputFolder")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default();
                        let include_sub = msg
                            .data
                            .get("includeSubfolders")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(true);

                        active_scan_cancel.store(true, Ordering::Relaxed);
                        active_scan_cancel = Arc::new(AtomicBool::new(false));
                        dropped_mode.store(false, Ordering::Relaxed);
                        let gen = scan_gen.fetch_add(1, Ordering::Relaxed) + 1;
                        thumbs.clear_cache();
                        emit_files_scan(
                            proxy.clone(),
                            Arc::clone(&thumbs),
                            gen,
                            PathBuf::from(input),
                            PathBuf::from(output),
                            include_sub,
                            Arc::clone(&active_scan_cancel),
                        );
                    }

                    "inspect_image" => {
                        if let Some(raw_path) = msg.data.get("path").and_then(|v| v.as_str()) {
                            let target = PathBuf::from(raw_path);
                            if !thumbs.is_allowed(&target) {
                                return;
                            }
                            let p_clone = proxy.clone();
                            thread::spawn(move || match inspect_image(&target) {
                                Ok(info) => emit(
                                    &p_clone,
                                    json!({
                                        "type": "inspect_done",
                                        "path": target.to_string_lossy().into_owned(),
                                        "width": info.width,
                                        "height": info.height,
                                        "file_size": info.file_size,
                                        "format": info.format,
                                        "animated": info.animated,
                                        "frames": info.frames,
                                        "error": Value::Null
                                    }),
                                ),
                                Err(e) => emit(
                                    &p_clone,
                                    json!({
                                        "type": "inspect_done",
                                        "path": target.to_string_lossy().into_owned(),
                                        "error": e
                                    }),
                                ),
                            });
                        }
                    }

                    "start_conversion" => {
                        if run_active.swap(true, Ordering::SeqCst) {
                            return;
                        }
                        cancel_flag.store(false, Ordering::Relaxed);

                        let opts_val = msg.data.get("options").cloned().unwrap_or(Value::Null);
                        let files: Vec<PathBuf> = msg
                            .data
                            .get("files")
                            .and_then(|v| v.as_array())
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|v| v.as_str().map(PathBuf::from))
                                    .filter(|p| thumbs.is_allowed(p))
                                    .collect()
                            })
                            .unwrap_or_default();

                        if files.is_empty() {
                            run_active.store(false, Ordering::Relaxed);
                            return;
                        }

                        let fmt = opts_val
                            .get("output_format")
                            .and_then(|v| v.as_str())
                            .and_then(OutputFormat::from_str_lossy)
                            .unwrap_or(OutputFormat::Webp);

                        let strip = opts_val
                            .get("strip_metadata")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);

                        let conv_opts = ConversionOptions {
                            input_folder: PathBuf::from(
                                opts_val.get("input_folder").and_then(|v| v.as_str()).unwrap_or_default(),
                            ),
                            output_folder: PathBuf::from(
                                opts_val.get("output_folder").and_then(|v| v.as_str()).unwrap_or_default(),
                            ),
                            output_format: fmt,
                            quality: opts_val.get("quality").and_then(|v| v.as_u64()).unwrap_or(90).clamp(1, 100) as u8,
                            include_subfolders: opts_val.get("include_subfolders").and_then(|v| v.as_bool()).unwrap_or(true),
                            preserve_structure: opts_val.get("preserve_structure").and_then(|v| v.as_bool()).unwrap_or(true),
                            overwrite: opts_val.get("overwrite").and_then(|v| v.as_bool()).unwrap_or(false),
                            replace_original: opts_val.get("replace_original").and_then(|v| v.as_bool()).unwrap_or(false),
                            preserve_metadata: !strip,
                            strip_metadata: strip,
                            preserve_timestamps: opts_val.get("preserve_timestamps").and_then(|v| v.as_bool()).unwrap_or(true),
                            preserve_animation: opts_val.get("preserve_animation").and_then(|v| v.as_bool()).unwrap_or(true),
                            resize_enabled: opts_val.get("resize_enabled").and_then(|v| v.as_bool()).unwrap_or(false),
                            max_width: opts_val.get("max_width_num").and_then(|v| v.as_u64()).map(|v| v as u32),
                            max_height: opts_val.get("max_height_num").and_then(|v| v.as_u64()).map(|v| v as u32),
                            allow_upscale: opts_val.get("allow_upscale").and_then(|v| v.as_bool()).unwrap_or(false),
                            background_color: opts_val
                                .get("background_color")
                                .and_then(|v| v.as_str())
                                .unwrap_or("#FFFFFF")
                                .to_string(),
                            name_pattern: opts_val
                                .get("name_pattern")
                                .and_then(|v| v.as_str())
                                .map(str::to_string),
                            timestamp: opts_val
                                .get("timestamp")
                                .and_then(|v| serde_json::from_value(v.clone()).ok()),
                            worker_threads: opts_val
                                .get("worker_threads")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(0) as usize,
                        };

                        let p_clone = proxy.clone();
                        let cancel_clone = Arc::clone(&cancel_flag);
                        let run_clone = Arc::clone(&run_active);

                        emit(&p_clone, json!({ "type": "batch_started", "total": files.len() }));
                        let _ = p_clone.send_event(UserEvent::ProgressBar {
                            state: ProgressState::Normal,
                            progress: Some(0),
                        });

                        thread::spawn(move || {
                            let started = Instant::now();
                            struct Agg {
                                success: usize,
                                skipped: usize,
                                errors: usize,
                                src_bytes: u64,
                                out_bytes: u64,
                                logs: Vec<Value>,
                                last_emit: Instant,
                            }
                            let agg = Mutex::new(Agg {
                                success: 0,
                                skipped: 0,
                                errors: 0,
                                src_bytes: 0,
                                out_bytes: 0,
                                logs: Vec::new(),
                                last_emit: Instant::now() - Duration::from_secs(1),
                            });

                            let results = run_batch(&conv_opts, &files, &cancel_clone, |index, total, res| {
                                let mut a = agg.lock().unwrap();
                                let kind = if res.success {
                                    a.success += 1;
                                    a.src_bytes += res.source_bytes;
                                    a.out_bytes += res.output_bytes;
                                    "ok"
                                } else if res.skipped {
                                    a.skipped += 1;
                                    "skip"
                                } else {
                                    a.errors += 1;
                                    "error"
                                };
                                let glyph = if res.success { "✓" } else if res.skipped { "•" } else { "✕" };
                                a.logs.push(json!({
                                    "kind": kind,
                                    "text": format!("{glyph} {} — {}", res.file_name, res.message)
                                }));

                                // Coalesce UI progress events (~20 Hz) so WebView stays silky-smooth.
                                if index == total || a.last_emit.elapsed() >= Duration::from_millis(50) {
                                    let elapsed = started.elapsed().as_secs_f64().max(0.01);
                                    let speed = index as f64 / elapsed;
                                    let eta = if speed > 0.0 && index < total {
                                        (total - index) as f64 / speed
                                    } else {
                                        0.0
                                    };
                                    let logs = std::mem::take(&mut a.logs);
                                    emit(
                                        &p_clone,
                                        json!({
                                            "type": "batch_progress",
                                            "index": index,
                                            "total": total,
                                            "success": a.success,
                                            "skipped": a.skipped,
                                            "errors": a.errors,
                                            "sourceBytes": a.src_bytes,
                                            "outputBytes": a.out_bytes,
                                            "speed": speed,
                                            "etaSec": eta,
                                            "latest": res,
                                            "logs": logs
                                        }),
                                    );
                                    let pct = ((index as f64 / total.max(1) as f64) * 100.0).round() as u64;
                                    let _ = p_clone.send_event(UserEvent::ProgressBar {
                                        state: ProgressState::Normal,
                                        progress: Some(pct.min(100)),
                                    });
                                    a.last_emit = Instant::now();
                                }
                            });

                            let (success, skipped, errors, src_bytes, out_bytes, leftover_logs) = {
                                let mut a = agg.lock().unwrap();
                                (
                                    a.success,
                                    a.skipped,
                                    a.errors,
                                    a.src_bytes,
                                    a.out_bytes,
                                    std::mem::take(&mut a.logs),
                                )
                            };
                            if !leftover_logs.is_empty() {
                                emit(
                                    &p_clone,
                                    json!({
                                        "type": "batch_progress",
                                        "index": results.len(),
                                        "total": files.len(),
                                        "success": success,
                                        "skipped": skipped,
                                        "errors": errors,
                                        "sourceBytes": src_bytes,
                                        "outputBytes": out_bytes,
                                        "speed": results.len() as f64 / started.elapsed().as_secs_f64().max(0.01),
                                        "etaSec": 0.0,
                                        "logs": leftover_logs
                                    }),
                                );
                            }

                            run_clone.store(false, Ordering::SeqCst);
                            let _ = p_clone.send_event(UserEvent::ProgressBar {
                                state: ProgressState::None,
                                progress: None,
                            });
                            emit(
                                &p_clone,
                                json!({
                                    "type": "batch_done",
                                    "total": files.len(),
                                    "success": success,
                                    "skipped": skipped,
                                    "errors": errors,
                                    "cancelled": cancel_clone.load(Ordering::Relaxed),
                                    "elapsedSec": started.elapsed().as_secs_f64(),
                                    "sourceBytes": src_bytes,
                                    "outputBytes": out_bytes
                                }),
                            );
                        });
                    }

                    "cancel_conversion" => {
                        if run_active.load(Ordering::Relaxed) {
                            cancel_flag.store(true, Ordering::Relaxed);
                        }
                    }

                    "check_updates" => {
                        let manual = msg
                            .data
                            .get("manual")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(true);
                        spawn_update_check(proxy.clone(), manual);
                    }

                    "install_update" => {
                        let url = msg
                            .data
                            .get("url")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        let size = msg
                            .data
                            .get("size")
                            .and_then(|v| v.as_u64())
                            .unwrap_or(0);
                        let p_clone = proxy.clone();
                        thread::spawn(move || {
                            match updater::download_and_install(&url, size, |downloaded, total| {
                                emit(
                                    &p_clone,
                                    json!({
                                        "type": "update_progress",
                                        "downloaded": downloaded,
                                        "total": total
                                    }),
                                );
                            }) {
                                Ok(()) => {
                                    emit(&p_clone, json!({ "type": "update_done", "error": Value::Null }));
                                    thread::sleep(Duration::from_millis(250));
                                    let _ = p_clone.send_event(UserEvent::ExitAfterUpdate);
                                }
                                Err(err) => {
                                    emit(&p_clone, json!({ "type": "update_done", "error": err }));
                                }
                            }
                        });
                    }

                    _ => {}
                }
            }

            _ => {}
        }
    });
}

fn spawn_update_check(proxy: EventLoopProxy<UserEvent>, manual: bool) {
    thread::spawn(move || match updater::check_for_updates() {
        Ok(info) => emit(
            &proxy,
            json!({
                "type": "update_checked",
                "info": info,
                "error": Value::Null,
                "manual": manual
            }),
        ),
        Err(err) => emit(
            &proxy,
            json!({
                "type": "update_checked",
                "info": Value::Null,
                "error": err,
                "manual": manual
            }),
        ),
    });
}

fn persist_geometry(
    window: &tao::window::Window,
    last_normal_geometry: Option<&str>,
    settings: &mut AppSettings,
    settings_state: &Arc<Mutex<AppSettings>>,
) {
    if let Ok(mut guard) = settings_state.lock() {
        *settings = guard.clone();
        if let Some(geo) = capture_geometry(window).or_else(|| last_normal_geometry.map(str::to_string)) {
            settings.window_geometry = geo.clone();
            guard.window_geometry = geo;
        }
    }
    let _ = save_settings(settings);
}
