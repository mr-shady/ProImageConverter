//! Per-user Windows Explorer context menu registration and multi-select batch coordination.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, SystemTime};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const KEY_CONVERT: &str =
    r"HKCU\Software\Classes\*\shell\ProImageConverter.Convert";
const KEY_DROP_TARGET: &str =
    r"HKCU\Software\Classes\*\shell\ProImageConverter.Convert\DropTarget";
const KEY_LEGACY_CONVERT: &str =
    r"HKCU\Software\Classes\SystemFileAssociations\image\shell\ProImageConverter.Convert";
const KEY_LEGACY_RESIZE: &str =
    r"HKCU\Software\Classes\SystemFileAssociations\image\shell\ProImageConverter.Resize";
// Windows skips SystemFileAssociations\image on .heic; wildcard * + AppliesTo covers single and mixed selections.
const APPLIES_TO_IMAGES: &str = "System.Kind:=picture OR System.FileExtension:=.heic OR System.FileExtension:=.heif OR System.FileExtension:=.hif OR System.FileExtension:=.avif OR System.FileExtension:=.webp OR System.FileExtension:=.tga OR System.FileExtension:=.pnm OR System.FileExtension:=.pbm OR System.FileExtension:=.qoi OR System.FileExtension:=.hdr OR System.FileExtension:=.dds OR System.FileExtension:=.exr OR System.FileExtension:=.ff OR System.FileExtension:=.svg OR System.FileExtension:=.svgz";
const CLSID_DROP_TARGET: &str = "{A9E4B7C1-3F58-4D2E-9C1A-7B6E8D4F2051}";
#[cfg(windows)]
const CLSID_DROP_TARGET_U128: u128 = 0xA9E4B7C1_3F58_4D2E_9C1A_7B6E8D4F2051;
const KEY_CLSID: &str =
    r"HKCU\Software\Classes\CLSID\{A9E4B7C1-3F58-4D2E-9C1A-7B6E8D4F2051}";

#[cfg(windows)]
fn run_reg(args: &[&str]) -> Result<(), String> {
    let output = Command::new("reg.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Failed to run reg.exe: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if err.is_empty() {
            format!("reg.exe exited with {}", output.status)
        } else {
            err
        })
    }
}

#[cfg(windows)]
fn key_exists(key: &str) -> bool {
    Command::new("reg.exe")
        .args(["query", key])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn value_exists(key: &str, value: &str) -> bool {
    Command::new("reg.exe")
        .args(["query", key, "/v", value])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
pub fn is_registered() -> bool {
    value_exists(KEY_CONVERT, "AppliesTo") && key_exists(KEY_DROP_TARGET) && key_exists(KEY_CLSID)
}

/// Transparently upgrade older SystemFileAssociations/static-command verbs to *\shell + COM DropTarget.
#[cfg(windows)]
pub fn upgrade_if_legacy(exe_path: &Path) {
    if (key_exists(KEY_CONVERT) || key_exists(KEY_LEGACY_CONVERT)) && !is_registered() {
        let _ = register(exe_path);
    }
}

#[cfg(not(windows))]
pub fn upgrade_if_legacy(_exe_path: &Path) {}

#[cfg(not(windows))]
pub fn is_registered() -> bool {
    false
}

#[cfg(windows)]
pub fn register(exe_path: &Path) -> Result<(), String> {
    let exe = exe_path.to_string_lossy();
    let icon = format!("{exe},0");
    let local_server_key = format!(r"{KEY_CLSID}\LocalServer32");
    let local_server_cmd = format!("\"{exe}\" --com-drop-target");

    // Clean up legacy Resize verb and SystemFileAssociations\image verb (which Windows skips on .heic).
    let _ = run_reg(&["delete", KEY_LEGACY_RESIZE, "/f"]);
    let _ = run_reg(&["delete", KEY_LEGACY_CONVERT, "/f"]);

    run_reg(&["add", KEY_CONVERT, "/ve", "/d", "Convert with Pro Image Converter", "/f"])?;
    run_reg(&["add", KEY_CONVERT, "/v", "Icon", "/d", &icon, "/f"])?;
    run_reg(&["add", KEY_CONVERT, "/v", "MultiSelectModel", "/d", "Player", "/f"])?;
    run_reg(&["add", KEY_CONVERT, "/v", "AppliesTo", "/d", APPLIES_TO_IMAGES, "/f"])?;
    run_reg(&["add", KEY_DROP_TARGET, "/v", "Clsid", "/d", CLSID_DROP_TARGET, "/f"])?;
    run_reg(&["add", KEY_CLSID, "/ve", "/d", "Pro Image Converter Drop Target", "/f"])?;
    run_reg(&["add", &local_server_key, "/ve", "/d", &local_server_cmd, "/f"])?;
    Ok(())
}

#[cfg(not(windows))]
pub fn register(_exe_path: &Path) -> Result<(), String> {
    Err("Windows Explorer context menu is only available on Windows.".into())
}

#[cfg(windows)]
pub fn unregister() -> Result<(), String> {
    for key in [KEY_LEGACY_RESIZE, KEY_LEGACY_CONVERT, KEY_CONVERT, KEY_CLSID] {
        // Ignore missing keys cleanly during uninstall or disable.
        let _ = run_reg(&["delete", key, "/f"]);
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn unregister() -> Result<(), String> {
    Ok(())
}

struct LockGuard(PathBuf);
impl Drop for LockGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn try_create_lock(path: &Path, stale_after: Duration) -> Option<LockGuard> {
    if let Ok(meta) = fs::metadata(path) {
        if let Ok(modified) = meta.modified() {
            if SystemTime::now()
                .duration_since(modified)
                .unwrap_or_default()
                > stale_after
            {
                let _ = fs::remove_file(path);
            }
        }
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .ok()
        .map(|_| LockGuard(path.to_path_buf()))
}

fn append_to_queue(queue_path: &Path, lock_path: &Path, files: &[PathBuf]) {
    let mut guard = None;
    for _ in 0..200 {
        if let Some(g) = try_create_lock(lock_path, Duration::from_secs(5)) {
            guard = Some(g);
            break;
        }
        thread::sleep(Duration::from_millis(15));
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(queue_path) {
        for p in files {
            let _ = writeln!(f, "{}", p.to_string_lossy());
        }
        let _ = f.flush();
    }
    drop(guard);
}

fn drain_queue(queue_path: &Path, lock_path: &Path) -> Vec<PathBuf> {
    let mut guard = None;
    for _ in 0..200 {
        if let Some(g) = try_create_lock(lock_path, Duration::from_secs(5)) {
            guard = Some(g);
            break;
        }
        thread::sleep(Duration::from_millis(15));
    }
    let out = match fs::read_to_string(queue_path) {
        Ok(content) => {
            let _ = fs::remove_file(queue_path);
            content
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(PathBuf::from)
                .collect()
        }
        Err(_) => Vec::new(),
    };
    drop(guard);
    out
}

/// Coalesce multi-selected Explorer launches (Windows spawns one process per file) into one batch.
/// Returns `Some(paths)` for the coordinator instance and `None` for secondary instances.
pub fn coordinate_quick_batch(mode: &str, initial_files: Vec<PathBuf>) -> Option<Vec<PathBuf>> {
    let dir = std::env::temp_dir().join(format!("ProImageConverter-ctx-{mode}"));
    let _ = fs::create_dir_all(&dir);
    let queue_path = dir.join("queue.txt");
    let queue_lock = dir.join("queue.lock");
    let runner_lock = dir.join("runner.lock");

    append_to_queue(&queue_path, &queue_lock, &initial_files);

    let _guard = try_create_lock(&runner_lock, Duration::from_secs(30))?;

    // Wait briefly so sibling instances spawned by Explorer finish appending their paths.
    let mut collected = Vec::new();
    let mut seen = HashSet::new();
    let mut idle_rounds = 0u32;

    thread::sleep(Duration::from_millis(220));
    loop {
        let batch = drain_queue(&queue_path, &queue_lock);
        if batch.is_empty() {
            idle_rounds += 1;
            if idle_rounds >= 4 {
                break;
            }
        } else {
            idle_rounds = 0;
            for p in batch {
                let key = p.to_string_lossy().to_lowercase();
                if p.exists() && seen.insert(key) {
                    collected.push(p);
                }
            }
        }
        thread::sleep(Duration::from_millis(90));
    }

    if collected.is_empty() {
        return None;
    }
    Some(collected)
}

/// Receive an unlimited list of selected files from Windows Explorer via out-of-process COM IDropTarget.
#[cfg(windows)]
pub fn receive_drop_target_files() -> Vec<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::sync::{Arc, Mutex};
    use windows::core::{implement, Interface, Ref, Result as WinResult, BOOL, GUID};
    use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, POINTL};
    use windows::Win32::System::Com::{
        CoRegisterClassObject, CoRevokeClassObject, IClassFactory, IClassFactory_Impl, IDataObject,
        CLSCTX_LOCAL_SERVER, DVASPECT_CONTENT, FORMATETC, REGCLS_SINGLEUSE, TYMED_HGLOBAL,
    };
    use windows::Win32::System::Ole::{
        IDropTarget, IDropTarget_Impl, OleInitialize, OleUninitialize, ReleaseStgMedium, CF_HDROP,
        DROPEFFECT, DROPEFFECT_COPY,
    };
    use windows::Win32::System::SystemServices::MODIFIERKEYS_FLAGS;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, KillTimer, PostQuitMessage, SetTimer, TranslateMessage, MSG,
        WM_TIMER,
    };

    unsafe fn extract_hdrop_paths(data_obj: &IDataObject) -> Vec<PathBuf> {
        let fmt = FORMATETC {
            cfFormat: CF_HDROP.0,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0 as u32,
        };
        let Ok(mut medium) = data_obj.GetData(&fmt) else {
            return Vec::new();
        };
        let mut paths = Vec::new();
        let mut seen = HashSet::new();
        let hdrop = HDROP(medium.u.hGlobal.0);
        if !hdrop.is_invalid() {
            let count = DragQueryFileW(hdrop, u32::MAX, None);
            paths.reserve(count as usize);
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, None);
                if len == 0 {
                    continue;
                }
                let mut buf = vec![0u16; len as usize + 1];
                let copied = DragQueryFileW(hdrop, i, Some(&mut buf));
                if copied > 0 {
                    let p = PathBuf::from(OsString::from_wide(&buf[..copied as usize]));
                    let key = p.to_string_lossy().to_lowercase();
                    if p.exists() && seen.insert(key) {
                        paths.push(p);
                    }
                }
            }
        }
        ReleaseStgMedium(&mut medium);
        paths
    }

    #[implement(IDropTarget)]
    struct DropTargetHandler {
        received: Arc<Mutex<Vec<PathBuf>>>,
    }

    impl IDropTarget_Impl for DropTargetHandler_Impl {
        fn DragEnter(
            &self,
            _pdataobj: Ref<'_, IDataObject>,
            _grfkeystate: MODIFIERKEYS_FLAGS,
            _pt: &POINTL,
            pdweffect: *mut DROPEFFECT,
        ) -> WinResult<()> {
            unsafe {
                if !pdweffect.is_null() {
                    *pdweffect = DROPEFFECT_COPY;
                }
            }
            Ok(())
        }

        fn DragOver(
            &self,
            _grfkeystate: MODIFIERKEYS_FLAGS,
            _pt: &POINTL,
            pdweffect: *mut DROPEFFECT,
        ) -> WinResult<()> {
            unsafe {
                if !pdweffect.is_null() {
                    *pdweffect = DROPEFFECT_COPY;
                }
            }
            Ok(())
        }

        fn DragLeave(&self) -> WinResult<()> {
            Ok(())
        }

        fn Drop(
            &self,
            pdataobj: Ref<'_, IDataObject>,
            _grfkeystate: MODIFIERKEYS_FLAGS,
            _pt: &POINTL,
            pdweffect: *mut DROPEFFECT,
        ) -> WinResult<()> {
            unsafe {
                if !pdweffect.is_null() {
                    *pdweffect = DROPEFFECT_COPY;
                }
                if let Some(data_obj) = pdataobj.as_ref() {
                    let paths = extract_hdrop_paths(data_obj);
                    if let Ok(mut guard) = self.received.lock() {
                        *guard = paths;
                    }
                }
                PostQuitMessage(0);
            }
            Ok(())
        }
    }

    #[implement(IClassFactory)]
    struct DropTargetFactory {
        received: Arc<Mutex<Vec<PathBuf>>>,
    }

    impl IClassFactory_Impl for DropTargetFactory_Impl {
        fn CreateInstance(
            &self,
            punkouter: Ref<'_, windows::core::IUnknown>,
            riid: *const GUID,
            ppvobject: *mut *mut core::ffi::c_void,
        ) -> WinResult<()> {
            if punkouter.is_some() {
                return Err(CLASS_E_NOAGGREGATION.into());
            }
            let target: IDropTarget = DropTargetHandler {
                received: Arc::clone(&self.received),
            }
            .into();
            unsafe { target.query(riid, ppvobject).ok() }
        }

        fn LockServer(&self, _flock: BOOL) -> WinResult<()> {
            Ok(())
        }
    }

    let received = Arc::new(Mutex::new(Vec::new()));
    unsafe {
        if OleInitialize(None).is_err() {
            return Vec::new();
        }
        let factory: IClassFactory = DropTargetFactory {
            received: Arc::clone(&received),
        }
        .into();
        let clsid = GUID::from_u128(CLSID_DROP_TARGET_U128);
        let cookie = match CoRegisterClassObject(&clsid, &factory, CLSCTX_LOCAL_SERVER, REGCLS_SINGLEUSE) {
            Ok(c) => c,
            Err(_) => {
                OleUninitialize();
                return Vec::new();
            }
        };

        // Exit cleanly after 15s if Explorer cancels activation without calling Drop.
        let timer_id = SetTimer(None, 0, 15_000, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.message == WM_TIMER && msg.wParam.0 == timer_id {
                break;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if timer_id != 0 {
            let _ = KillTimer(None, timer_id);
        }
        let _ = CoRevokeClassObject(cookie);
        OleUninitialize();
    }

    received
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default()
}

#[cfg(not(windows))]
pub fn receive_drop_target_files() -> Vec<PathBuf> {
    Vec::new()
}
