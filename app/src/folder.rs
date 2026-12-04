//! The system folder dialog, so an export can go wherever the author wants it,
//! plus a way to open that folder afterwards. Windows only; elsewhere Folio
//! simply asks for the path by hand.

use std::path::{Path, PathBuf};

#[cfg(windows)]
pub fn pick_folder(title: &str, start: Option<&Path>) -> Option<PathBuf> {
    use std::ffi::c_void;

    const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
    const BIF_USENEWUI: u32 = 0x0050;
    const BFFM_INITIALIZED: u32 = 1;
    const BFFM_SETSELECTIONW: u32 = 0x0467;
    const COINIT_APARTMENTTHREADED: u32 = 0x2;

    #[repr(C)]
    struct BrowseInfo {
        hwnd_owner: isize,
        pidl_root: *const c_void,
        display_name: *mut u16,
        title: *const u16,
        flags: u32,
        callback: Option<unsafe extern "system" fn(isize, u32, isize, isize) -> i32>,
        callback_data: isize,
        image: i32,
    }

    unsafe extern "system" fn select_start(
        hwnd: isize,
        message: u32,
        _param: isize,
        data: isize,
    ) -> i32 {
        if message == BFFM_INITIALIZED && data != 0 {
            SendMessageW(hwnd, BFFM_SETSELECTIONW, 1, data);
        }
        0
    }

    #[link(name = "shell32")]
    extern "system" {
        fn SHBrowseForFolderW(info: *mut BrowseInfo) -> *mut c_void;
        fn SHGetPathFromIDListW(pidl: *const c_void, path: *mut u16) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> isize;
        fn SendMessageW(hwnd: isize, message: u32, wparam: usize, lparam: isize) -> isize;
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *const c_void, mode: u32) -> i32;
        fn CoUninitialize();
        fn CoTaskMemFree(memory: *const c_void);
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let title = wide(title);
    let start_wide = start.map(|path| wide(&path.to_string_lossy()));
    let mut display = [0u16; 260];
    let mut info = BrowseInfo {
        hwnd_owner: unsafe { GetActiveWindow() },
        pidl_root: std::ptr::null(),
        display_name: display.as_mut_ptr(),
        title: title.as_ptr(),
        flags: BIF_RETURNONLYFSDIRS | BIF_USENEWUI,
        callback: Some(select_start),
        callback_data: start_wide.as_ref().map_or(0, |path| path.as_ptr() as isize),
        image: 0,
    };

    unsafe {
        // The newer dialog style wants COM on this thread.
        let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED);
        let pidl = SHBrowseForFolderW(&mut info);
        let chosen = if pidl.is_null() {
            None
        } else {
            let mut path = [0u16; 1024];
            let ok = SHGetPathFromIDListW(pidl, path.as_mut_ptr());
            CoTaskMemFree(pidl);
            if ok == 0 {
                None
            } else {
                let len = path.iter().position(|&unit| unit == 0).unwrap_or(0);
                let text = String::from_utf16_lossy(&path[..len]);
                if text.trim().is_empty() {
                    None
                } else {
                    Some(PathBuf::from(text))
                }
            }
        };
        if com >= 0 {
            CoUninitialize();
        }
        chosen
    }
}

#[cfg(not(windows))]
pub fn pick_folder(_title: &str, _start: Option<&Path>) -> Option<PathBuf> {
    None
}

/// The system file dialog for a cover image. Windows only; elsewhere the
/// caller gets `None` and can fall back to drag and drop or a typed path.
#[cfg(windows)]
pub fn pick_image(title: &str, start: Option<&Path>) -> Option<PathBuf> {
    use std::ffi::c_void;

    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_EXPLORER: u32 = 0x0008_0000;
    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;

    #[repr(C)]
    struct OpenFileNameW {
        l_struct_size: u32,
        hwnd_owner: isize,
        h_instance: isize,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *const u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *const u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        lpstr_cust_data: *const u16,
        lpfn_hook: Option<unsafe extern "system" fn(isize, u32, usize, isize) -> usize>,
        lp_template_name: *const u16,
        pv_reserved: *mut c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(info: *mut OpenFileNameW) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetActiveWindow() -> isize;
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let filter: Vec<u16> =
        "Images (*.png;*.jpg;*.jpeg)\0*.png;*.jpg;*.jpeg\0All files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();
    let title = wide(title);
    let start_wide = start.map(|path| wide(&path.to_string_lossy()));
    let mut file = [0u16; 1024];

    let mut info = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: unsafe { GetActiveWindow() },
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null(),
        n_max_cust_filter: 0,
        n_filter_index: 0,
        lpstr_file: file.as_mut_ptr(),
        n_max_file: file.len() as u32,
        lpstr_file_title: std::ptr::null(),
        n_max_file_title: 0,
        lpstr_initial_dir: start_wide
            .as_ref()
            .map_or(std::ptr::null(), |path| path.as_ptr()),
        lpstr_title: title.as_ptr(),
        flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_EXPLORER | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        lpstr_cust_data: std::ptr::null(),
        lpfn_hook: None,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    let chosen = unsafe { GetOpenFileNameW(&mut info) };
    if chosen == 0 {
        return None;
    }
    let len = file.iter().position(|&unit| unit == 0).unwrap_or(0);
    let text = String::from_utf16_lossy(&file[..len]);
    if text.trim().is_empty() {
        None
    } else {
        Some(PathBuf::from(text))
    }
}

#[cfg(not(windows))]
pub fn pick_image(_title: &str, _start: Option<&Path>) -> Option<PathBuf> {
    None
}

/// Show a folder in the system's file manager.
pub fn open_folder(path: &Path) {
    #[cfg(windows)]
    let opener = "explorer";
    #[cfg(not(windows))]
    let opener = "xdg-open";
    let _ = std::process::Command::new(opener).arg(path).spawn();
}
