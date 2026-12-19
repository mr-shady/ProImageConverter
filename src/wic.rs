//! Optional Windows Imaging Component (WIC) decoder fallback.
//! Enables decoding HEIC/HEIF/AVIF/Camera RAW when Windows codecs are installed.

use std::path::Path;

#[cfg(windows)]
mod imp {
    use super::*;
    use image::{DynamicImage, RgbaImage};
    use windows::core::{GUID, HSTRING};
    use windows::Win32::Foundation::GENERIC_ACCESS_RIGHTS;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_ContainerFormatHeif, GUID_WICPixelFormat32bppRGBA,
        IWICBitmapSource, IWICImagingFactory, WICBitmapInterpolationModeFant,
        WICBitmapInterpolationModeLinear, WICConvertBitmapSource, WICDecodeMetadataCacheOnDemand,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
        COINIT_MULTITHREADED,
    };

    const GENERIC_READ_FLAG: GENERIC_ACCESS_RIGHTS = GENERIC_ACCESS_RIGHTS(0x8000_0000);
    // Microsoft Raw Image Extension / WIC RAW container GUID.
    const GUID_CONTAINER_RAW: GUID = GUID::from_u128(0xfe99ce60_f19c_433c_a3ae_00acefa9ca21);
    const GUID_CONTAINER_AVIF: GUID = GUID::from_u128(0x558f53f6_8934_4a9c_a54a_28d2e2ef5e1f);

    struct ComGuard(bool);

    impl ComGuard {
        fn init() -> Self {
            // S_OK (0) or S_FALSE (1) means we balance with CoUninitialize.
            // RPC_E_CHANGED_MODE means COM is already initialized on this thread.
            let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
            Self(hr.is_ok())
        }
    }

    impl Drop for ComGuard {
        fn drop(&mut self) {
            if self.0 {
                unsafe { CoUninitialize() };
            }
        }
    }

    #[derive(Debug, Clone, Copy, Default)]
    pub struct WicCapabilities {
        pub heic_decode: bool,
        pub avif_decode: bool,
        pub raw_decode: bool,
    }

    pub fn probe_capabilities() -> WicCapabilities {
        let _com = ComGuard::init();
        let Ok(factory): Result<IWICImagingFactory, _> =
            (unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) })
        else {
            return WicCapabilities::default();
        };

        let has_decoder = |guid: &GUID| -> bool {
            unsafe { factory.CreateDecoder(guid, std::ptr::null()) }.is_ok()
        };

        WicCapabilities {
            heic_decode: has_decoder(&GUID_ContainerFormatHeif),
            avif_decode: has_decoder(&GUID_CONTAINER_AVIF),
            raw_decode: has_decoder(&GUID_CONTAINER_RAW),
        }
    }

    fn source_to_dynamic_image(source: &IWICBitmapSource) -> Result<DynamicImage, String> {
        let rgba_source = unsafe { WICConvertBitmapSource(&GUID_WICPixelFormat32bppRGBA, source) }
            .map_err(|e| format!("WIC format conversion failed: {e}"))?;

        let mut width = 0u32;
        let mut height = 0u32;
        unsafe { rgba_source.GetSize(&mut width, &mut height) }
            .map_err(|e| format!("WIC GetSize failed: {e}"))?;

        if width == 0 || height == 0 {
            return Err("Decoded WIC image has zero dimensions.".into());
        }

        let stride = width
            .checked_mul(4)
            .ok_or_else(|| "Image dimensions overflow buffer size.".to_string())?;
        let total_bytes = (stride as usize)
            .checked_mul(height as usize)
            .ok_or_else(|| "Image buffer size overflow.".to_string())?;

        let mut pixels = vec![0u8; total_bytes];
        unsafe { rgba_source.CopyPixels(std::ptr::null(), stride, &mut pixels) }
            .map_err(|e| format!("WIC CopyPixels failed: {e}"))?;

        let img = RgbaImage::from_raw(width, height, pixels)
            .ok_or_else(|| "Failed to build RGBA image from WIC pixels.".to_string())?;
        Ok(DynamicImage::ImageRgba8(img))
    }

    fn open_wic_frame(path: &Path) -> Result<(IWICImagingFactory, windows::Win32::Graphics::Imaging::IWICBitmapFrameDecode), String> {
        let factory: IWICImagingFactory =
            unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }
                .map_err(|e| format!("WIC init failed: {e}"))?;
        let wide_path = HSTRING::from(path.as_os_str());
        let decoder = unsafe {
            factory.CreateDecoderFromFilename(
                &wide_path,
                None,
                GENERIC_READ_FLAG,
                WICDecodeMetadataCacheOnDemand,
            )
        }
        .map_err(|e| format!("WIC could not open image: {e}"))?;
        let frame = unsafe { decoder.GetFrame(0) }
            .map_err(|e| format!("WIC could not read frame: {e}"))?;
        Ok((factory, frame))
    }

    pub fn decode_with_wic(path: &Path) -> Result<DynamicImage, String> {
        let _com = ComGuard::init();
        let (_factory, frame) = open_wic_frame(path)?;
        let base: IWICBitmapSource = frame.into();
        source_to_dynamic_image(&base)
    }

    pub fn decode_with_wic_fit(
        path: &Path,
        max_w: Option<u32>,
        max_h: Option<u32>,
        allow_thumb: bool,
        high_quality: bool,
    ) -> Result<DynamicImage, String> {
        let _com = ComGuard::init();
        let (factory, frame) = open_wic_frame(path)?;

        // Fast path: reuse embedded HEIF/RAW thumbnail for small gallery previews.
        if allow_thumb {
            let max_dim = max_w.unwrap_or(0).max(max_h.unwrap_or(0));
            if let Ok(thumb) = unsafe { frame.GetThumbnail() } {
                let (mut tw, mut th) = (0u32, 0u32);
                if unsafe { thumb.GetSize(&mut tw, &mut th) }.is_ok()
                    && tw.max(th) >= (max_dim / 2).max(96)
                {
                    if let Ok(img) = source_to_dynamic_image(&thumb) {
                        return Ok(img);
                    }
                }
            }
        }

        let (mut width, mut height) = (0u32, 0u32);
        unsafe { frame.GetSize(&mut width, &mut height) }
            .map_err(|e| format!("WIC GetSize failed: {e}"))?;
        if width == 0 || height == 0 {
            return Err("Decoded WIC image has zero dimensions.".into());
        }

        let scale = match (max_w, max_h) {
            (Some(tw), Some(th)) => (tw as f64 / width as f64).min(th as f64 / height as f64),
            (Some(tw), None) => tw as f64 / width as f64,
            (None, Some(th)) => th as f64 / height as f64,
            (None, None) => 1.0,
        };
        // Only downscale inside WIC; upscaling stays in fast_image_resize Lanczos3.
        if scale >= 1.0 {
            let base: IWICBitmapSource = frame.into();
            return source_to_dynamic_image(&base);
        }

        let dst_w = ((width as f64 * scale).round() as u32).max(1);
        let dst_h = ((height as f64 * scale).round() as u32).max(1);
        let scaler = unsafe { factory.CreateBitmapScaler() }
            .map_err(|e| format!("WIC CreateBitmapScaler failed: {e}"))?;
        let mode = if high_quality {
            WICBitmapInterpolationModeFant
        } else {
            WICBitmapInterpolationModeLinear
        };
        unsafe { scaler.Initialize(&frame, dst_w, dst_h, mode) }
            .map_err(|e| format!("WIC scaler init failed: {e}"))?;
        let base: IWICBitmapSource = scaler.into();
        source_to_dynamic_image(&base)
    }

    pub fn decode_with_wic_scaled(path: &Path, max_dim: u32) -> Result<DynamicImage, String> {
        decode_with_wic_fit(path, Some(max_dim), Some(max_dim), max_dim <= 260, max_dim > 260)
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use image::DynamicImage;

    #[derive(Debug, Clone, Copy, Default)]
    pub struct WicCapabilities {
        pub heic_decode: bool,
        pub avif_decode: bool,
        pub raw_decode: bool,
    }

    pub fn probe_capabilities() -> WicCapabilities {
        WicCapabilities::default()
    }

    pub fn decode_with_wic(_path: &Path) -> Result<DynamicImage, String> {
        Err("WIC decoder is only available on Windows.".into())
    }

    pub fn decode_with_wic_fit(
        _path: &Path,
        _max_w: Option<u32>,
        _max_h: Option<u32>,
        _allow_thumb: bool,
        _high_quality: bool,
    ) -> Result<DynamicImage, String> {
        Err("WIC decoder is only available on Windows.".into())
    }

    pub fn decode_with_wic_scaled(_path: &Path, _max_dim: u32) -> Result<DynamicImage, String> {
        Err("WIC decoder is only available on Windows.".into())
    }
}

pub use imp::{decode_with_wic, decode_with_wic_scaled, probe_capabilities};
