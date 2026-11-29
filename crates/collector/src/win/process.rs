use std::collections::HashMap;
use std::sync::Mutex;

use dw_core::AppId;
use windows::core::{HSTRING, PWSTR};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};

static DESCRIPTIONS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

pub fn app_for_pid(pid: u32) -> Option<AppId> {
    if pid == 0 || pid == 4 {
        return Some(AppId::system());
    }
    let path = image_path(pid)?;
    let key = path.to_lowercase();
    let name = {
        let mut cache = DESCRIPTIONS.lock().unwrap();
        let cache = cache.get_or_insert_with(HashMap::new);
        if cache.len() > 2000 {
            cache.clear();
        }
        cache
            .entry(key.clone())
            .or_insert_with(|| file_description(&path).unwrap_or_else(|| crate::name_from_path(&path)))
            .clone()
    };
    Some(AppId { key, name })
}

fn image_path(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len);
        let _ = CloseHandle(h);
        r.ok()?;
        Some(String::from_utf16_lossy(&buf[..len as usize]))
    }
}

/// Reads the "FileDescription" version resource, e.g. "Google Chrome".
pub(super) fn file_description(path: &str) -> Option<String> {
    unsafe {
        let wpath = HSTRING::from(path);
        let size = GetFileVersionInfoSizeW(&wpath, None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(&wpath, None, size, data.as_mut_ptr().cast()).ok()?;

        let mut ptr = std::ptr::null_mut();
        let mut len = 0u32;
        let mut langs: Vec<(u16, u16)> = Vec::new();
        if VerQueryValueW(data.as_ptr().cast(), &HSTRING::from("\\VarFileInfo\\Translation"), &mut ptr, &mut len)
            .as_bool()
            && len >= 4
        {
            let words = std::slice::from_raw_parts(ptr as *const u16, (len / 2) as usize);
            langs.extend(words.chunks_exact(2).map(|c| (c[0], c[1])));
        }
        langs.extend([(0x0409, 0x04b0), (0x0409, 0x04e4), (0x0000, 0x04b0)]);
        for (lang, cp) in langs {
            let q = HSTRING::from(format!("\\StringFileInfo\\{lang:04x}{cp:04x}\\FileDescription"));
            if VerQueryValueW(data.as_ptr().cast(), &q, &mut ptr, &mut len).as_bool() && len > 1 {
                let s = std::slice::from_raw_parts(ptr as *const u16, len as usize);
                let s = String::from_utf16_lossy(s);
                let s = s.trim_end_matches('\0').trim();
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn own_process() {
        let app = super::app_for_pid(std::process::id()).unwrap();
        assert!(app.key.ends_with(".exe"));
        assert!(!app.name.is_empty());
    }
}
