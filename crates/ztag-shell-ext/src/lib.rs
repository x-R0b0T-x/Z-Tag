#![allow(non_snake_case)]

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use std::sync::Mutex;

use windows::core::{
    implement, Error, Interface, Result, GUID, HRESULT, PCWSTR, PWSTR,
};
use windows::Win32::Foundation::{
    BOOL, CLASS_E_CLASSNOTAVAILABLE, E_FAIL, E_NOTIMPL, E_POINTER, HMODULE, MAX_PATH, S_FALSE, S_OK,
};
use windows::Win32::System::Com::{
    CoTaskMemAlloc, IBindCtx, IClassFactory, IClassFactory_Impl, IPersist, IPersistFile,
    IPersistFile_Impl, IPersist_Impl, STGM,
};
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;
use windows::Win32::System::Threading::{
    CreateProcessW, CREATE_NO_WINDOW, PROCESS_INFORMATION, STARTUPINFOW,
};
use windows::Win32::UI::Shell::{
    IEnumExplorerCommand, IExplorerCommand, IExplorerCommand_Impl, IQueryInfo, IQueryInfo_Impl,
    IShellItemArray, ECS_ENABLED, ECS_HIDDEN, ECF_DEFAULT, QITIPF_FLAGS, SIGDN_FILESYSPATH,
};

/// {E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1001}
pub const CLSID_ZTAG_EXPLORER_COMMAND: GUID =
    GUID::from_u128(0xe7a94b10_6d2c_4f8b_9a31_7c5e8f2b1001);

/// {E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1002}
pub const CLSID_ZTAG_INFOTIP: GUID = GUID::from_u128(0xe7a94b10_6d2c_4f8b_9a31_7c5e8f2b1002);

static MODULE_HANDLE: AtomicIsize = AtomicIsize::new(0);
static DLL_REF_COUNT: AtomicU32 = AtomicU32::new(0);

fn alloc_co_pwstr(s: &str) -> Result<PWSTR> {
    let wide: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        let ptr = CoTaskMemAlloc(byte_len) as *mut u16;
        if ptr.is_null() {
            return Err(Error::from_hresult(E_POINTER));
        }
        std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
        Ok(PWSTR(ptr))
    }
}

fn get_module_dir() -> Option<PathBuf> {
    let raw = MODULE_HANDLE.load(Ordering::Acquire);
    if raw == 0 {
        return None;
    }
    let hmod = HMODULE(raw as *mut c_void);
    let mut buf = vec![0u16; MAX_PATH as usize];
    let len = unsafe { GetModuleFileNameW(hmod, &mut buf) } as usize;
    if len == 0 {
        return None;
    }
    let path_str = String::from_utf16_lossy(&buf[..len]);
    PathBuf::from(path_str).parent().map(|p| p.to_path_buf())
}

fn extract_paths(psiitemarray: Option<&IShellItemArray>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let Some(arr) = psiitemarray else {
        return paths;
    };
    let count = unsafe { arr.GetCount().unwrap_or(0) };
    for i in 0..count {
        if let Ok(item) = unsafe { arr.GetItemAt(i) } {
            if let Ok(pwstr) = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) } {
                let s = unsafe { pwstr.to_string().unwrap_or_default() };
                unsafe {
                    windows::Win32::System::Com::CoTaskMemFree(Some(pwstr.0 as *const c_void));
                }
                if !s.is_empty() {
                    paths.push(PathBuf::from(s));
                }
            }
        }
    }
    paths
}

fn resolve_ztag_exe() -> Option<PathBuf> {
    let dir = get_module_dir()?;
    if let Ok(raw) = std::fs::read_to_string(dir.join("ztag_exe_path.txt")) {
        let p = PathBuf::from(raw.trim());
        if p.exists() {
            return Some(p);
        }
    }
    for name in ["Z-Tag.exe", "z-tag.exe"] {
        let candidate = dir.join(name);
        if candidate.exists() {
            return Some(candidate);
        }
    }
    None
}

fn launch_ztag_with_paths(paths: &[PathBuf]) -> Result<()> {
    let exe = resolve_ztag_exe().ok_or_else(|| Error::from_hresult(E_FAIL))?;

    let pid = std::process::id();
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp_file = std::env::temp_dir().join(format!("ztag_launch_{}_{}.txt", pid, nanos));

    let content = paths
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&temp_file, content.as_bytes()).map_err(|_| Error::from_hresult(E_FAIL))?;

    let cmd = format!(
        "\"{}\" --paths-file \"{}\"",
        exe.to_string_lossy(),
        temp_file.to_string_lossy()
    );
    let mut cmd_wide: Vec<u16> = cmd.encode_utf16().chain(std::iter::once(0)).collect();

    let mut si = STARTUPINFOW::default();
    si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi = PROCESS_INFORMATION::default();

    let ok = unsafe {
        CreateProcessW(
            PCWSTR::null(),
            PWSTR(cmd_wide.as_mut_ptr()),
            None,
            None,
            false,
            CREATE_NO_WINDOW,
            None,
            None,
            &si,
            &mut pi,
        )
    };
    if ok.is_err() {
        return Err(Error::from_hresult(E_FAIL));
    }
    unsafe {
        let _ = windows::Win32::Foundation::CloseHandle(pi.hProcess);
        let _ = windows::Win32::Foundation::CloseHandle(pi.hThread);
    }
    Ok(())
}

// =========================================================================
// IExplorerCommand — Windows 11 top-level right-click menu entry ("Z-Tag")
// =========================================================================

#[implement(IExplorerCommand)]
struct ZTagExplorerCommand;

impl IExplorerCommand_Impl for ZTagExplorerCommand_Impl {
    fn GetTitle(&self, _psiitemarray: Option<&IShellItemArray>) -> Result<PWSTR> {
        alloc_co_pwstr("Z-Tag")
    }

    fn GetIcon(&self, _psiitemarray: Option<&IShellItemArray>) -> Result<PWSTR> {
        if let Some(exe) = resolve_ztag_exe() {
            let icon_spec = format!("{},0", exe.to_string_lossy());
            return alloc_co_pwstr(&icon_spec);
        }
        Err(Error::from_hresult(E_FAIL))
    }

    fn GetToolTip(&self, _psiitemarray: Option<&IShellItemArray>) -> Result<PWSTR> {
        alloc_co_pwstr("Edit audio tags and covers with Z-Tag")
    }

    fn GetCanonicalName(&self) -> Result<GUID> {
        Ok(CLSID_ZTAG_EXPLORER_COMMAND)
    }

    fn GetState(&self, psiitemarray: Option<&IShellItemArray>, _foktobeslow: BOOL) -> Result<u32> {
        let paths = extract_paths(psiitemarray);
        if paths.is_empty() {
            return Ok(ECS_HIDDEN.0 as u32);
        }
        let any_supported = paths
            .iter()
            .any(|p| p.is_dir() || ztag_core::formats::is_supported_audio(p));
        if any_supported {
            Ok(ECS_ENABLED.0 as u32)
        } else {
            Ok(ECS_HIDDEN.0 as u32)
        }
    }

    fn Invoke(&self, psiitemarray: Option<&IShellItemArray>, _pbc: Option<&IBindCtx>) -> Result<()> {
        let paths = extract_paths(psiitemarray);
        if paths.is_empty() {
            return Ok(());
        }
        launch_ztag_with_paths(&paths)
    }

    fn GetFlags(&self) -> Result<u32> {
        Ok(ECF_DEFAULT.0 as u32)
    }

    fn EnumSubCommands(&self) -> Result<IEnumExplorerCommand> {
        Err(Error::from_hresult(E_NOTIMPL))
    }
}

// =========================================================================
// IQueryInfo + IPersistFile — Windows Explorer hover tooltip (InfoTip)
// =========================================================================

#[implement(IPersistFile, IPersist, IQueryInfo)]
struct ZTagInfoTip {
    path: Mutex<Option<PathBuf>>,
}

impl Default for ZTagInfoTip {
    fn default() -> Self {
        Self {
            path: Mutex::new(None),
        }
    }
}

impl IPersist_Impl for ZTagInfoTip_Impl {
    fn GetClassID(&self) -> Result<GUID> {
        Ok(CLSID_ZTAG_INFOTIP)
    }
}

impl IPersistFile_Impl for ZTagInfoTip_Impl {
    fn IsDirty(&self) -> HRESULT {
        S_FALSE
    }

    fn Load(&self, pszfilename: &PCWSTR, _dwmode: STGM) -> Result<()> {
        let s = unsafe { pszfilename.to_string().map_err(|_| Error::from_hresult(E_FAIL))? };
        if let Ok(mut guard) = self.path.lock() {
            *guard = Some(PathBuf::from(s));
        }
        Ok(())
    }

    fn Save(&self, _pszfilename: &PCWSTR, _fremember: BOOL) -> Result<()> {
        Err(Error::from_hresult(E_NOTIMPL))
    }

    fn SaveCompleted(&self, _pszfilename: &PCWSTR) -> Result<()> {
        Ok(())
    }

    fn GetCurFile(&self) -> Result<PWSTR> {
        let guard = self.path.lock().map_err(|_| Error::from_hresult(E_FAIL))?;
        let p = guard.as_ref().ok_or_else(|| Error::from_hresult(E_FAIL))?;
        alloc_co_pwstr(&p.to_string_lossy())
    }
}

impl IQueryInfo_Impl for ZTagInfoTip_Impl {
    fn GetInfoTip(&self, _dwflags: &QITIPF_FLAGS) -> Result<PWSTR> {
        let p_opt = self
            .path
            .lock()
            .ok()
            .and_then(|g| g.clone());
        let Some(path) = p_opt else {
            return Err(Error::from_hresult(E_FAIL));
        };
        let tip = ztag_core::infotip::format_explorer_infotip(&path)
            .ok_or_else(|| Error::from_hresult(E_FAIL))?;
        alloc_co_pwstr(&tip)
    }

    fn GetInfoFlags(&self) -> Result<u32> {
        Ok(0)
    }
}

// =========================================================================
// IClassFactory + DLL Exports
// =========================================================================

#[implement(IClassFactory)]
struct ZTagClassFactory {
    clsid: GUID,
}

impl IClassFactory_Impl for ZTagClassFactory_Impl {
    fn CreateInstance(
        &self,
        punkouter: Option<&windows::core::IUnknown>,
        riid: *const GUID,
        ppvobject: *mut *mut c_void,
    ) -> Result<()> {
        if ppvobject.is_null() {
            return Err(Error::from_hresult(E_POINTER));
        }
        unsafe { *ppvobject = std::ptr::null_mut() };
        if punkouter.is_some() {
            return Err(Error::from_hresult(HRESULT(0x80040110u32 as i32))); // CLASS_E_NOAGGREGATION
        }

        if self.clsid == CLSID_ZTAG_EXPLORER_COMMAND {
            let cmd: IExplorerCommand = ZTagExplorerCommand.into();
            unsafe { cmd.query(riid, ppvobject).ok() }
        } else if self.clsid == CLSID_ZTAG_INFOTIP {
            let tip: IQueryInfo = ZTagInfoTip::default().into();
            unsafe { tip.query(riid, ppvobject).ok() }
        } else {
            Err(Error::from_hresult(CLASS_E_CLASSNOTAVAILABLE))
        }
    }

    fn LockServer(&self, flock: BOOL) -> Result<()> {
        if flock.as_bool() {
            DLL_REF_COUNT.fetch_add(1, Ordering::AcqRel);
        } else {
            DLL_REF_COUNT.fetch_sub(1, Ordering::AcqRel);
        }
        Ok(())
    }
}

#[no_mangle]
pub unsafe extern "system" fn DllMain(
    hinst_dll: HMODULE,
    fdw_reason: u32,
    _lpv_reserved: *mut c_void,
) -> BOOL {
    if fdw_reason == DLL_PROCESS_ATTACH {
        MODULE_HANDLE.store(hinst_dll.0 as isize, Ordering::Release);
    }
    BOOL(1)
}

#[no_mangle]
pub unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    if ppv.is_null() || rclsid.is_null() || riid.is_null() {
        return E_POINTER;
    }
    *ppv = std::ptr::null_mut();
    let clsid = *rclsid;
    if clsid != CLSID_ZTAG_EXPLORER_COMMAND && clsid != CLSID_ZTAG_INFOTIP {
        return CLASS_E_CLASSNOTAVAILABLE;
    }
    let factory: IClassFactory = ZTagClassFactory { clsid }.into();
    factory.query(riid, ppv)
}

#[no_mangle]
pub unsafe extern "system" fn DllCanUnloadNow() -> HRESULT {
    if DLL_REF_COUNT.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}
