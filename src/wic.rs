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
        IWICImagingFactory, WICConvertBitmapSource, WICDecodeMetadataCacheOnDemand,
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

    pub fn decode_with_wic(path: &Path) -> Result<DynamicImage, String> {
        let _com = ComGuard::init();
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

        let rgba_source = unsafe { WICConvertBitmapSource(&GUID_WICPixelFormat32bppRGBA, &frame) }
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
}

pub use imp::{decode_with_wic, probe_capabilities};
