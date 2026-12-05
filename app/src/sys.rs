//! OS integration: foreground app, autostart, widget pinning, single instance.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::Duration;

use slint::winit_030::winit;

/// Binds the UI lock port. If another instance owns it, asks that instance
/// to show its window and returns `None`.
pub fn single_instance() -> Option<TcpListener> {
    let addr = SocketAddr::from(([127, 0, 0, 1], dw_ipc::UI_LOCK_PORT));
    match TcpListener::bind(addr) {
        Ok(l) => Some(l),
        Err(_) => {
            if let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) {
                let _ = s.write_all(b"show\n");
            }
            None
        }
    }
}

/// Calls `on_show` whenever a second instance is launched.
pub fn listen(l: TcpListener, on_show: impl Fn() + Send + 'static) {
    std::thread::Builder::new()
        .name("ui-lock".into())
        .stack_size(64 * 1024)
        .spawn(move || {
            for s in l.incoming().flatten() {
                let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
                let mut line = String::new();
                if BufReader::new(s).read_line(&mut line).is_ok() && line.trim() == "show" {
                    on_show();
                }
            }
        })
        .ok();
}

fn exe() -> String {
    std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default()
}

#[cfg(windows)]
mod imp {
    use super::*;
    use windows::core::{w, HSTRING};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Registry::{RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ};
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetForegroundWindow, GetWindowThreadProcessId, SetWindowLongPtrW, GWLP_HWNDPARENT,
    };
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    const RUN_KEY: windows::core::PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");

    pub fn foreground_pid() -> Option<u32> {
        unsafe {
            let h = GetForegroundWindow();
            if h.is_invalid() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, Some(&mut pid));
            (pid != 0).then_some(pid)
        }
    }

    pub fn foreground_supported() -> bool {
        true
    }

    pub fn set_autostart(on: bool) -> anyhow::Result<()> {
        unsafe {
            let err = if on {
                let cmd: Vec<u16> = format!("\"{}\" --background", exe()).encode_utf16().chain([0]).collect();
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN_KEY,
                    w!("DataWatch"),
                    REG_SZ.0,
                    Some(cmd.as_ptr().cast()),
                    (cmd.len() * 2) as u32,
                )
            } else {
                let e = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, w!("DataWatch"));
                if e.0 == 2 {
                    return Ok(()); // ERROR_FILE_NOT_FOUND: already off
                }
                e
            };
            err.ok().map_err(|e| anyhow::anyhow!("registry: {e}"))
        }
    }

    pub fn system_dark() -> Option<bool> {
        use windows::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_DWORD};
        let mut v = 1u32;
        let mut size = 4u32;
        unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
                w!("AppsUseLightTheme"),
                RRF_RT_REG_DWORD,
                None,
                Some(std::ptr::from_mut(&mut v).cast()),
                Some(&mut size),
            )
            .ok()
            .ok()?;
        }
        Some(v == 0)
    }

    /// The app's own icon as RGBA (`key` is the lower-cased exe path or a Store
    /// package family name). Order: icon embedded in the exe, the icon of the main
    /// program next to a helper exe, then whatever the shell shows for it.
    pub fn app_icon(key: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
        if key.ends_with(".exe") {
            return extract_icon(key, size)
                .or_else(|| sibling_icon(key, size))
                .or_else(|| shell_icon(key, size).filter(|i| !is_generic_exe_icon(i)));
        }
        let aumid = package_app(key)?.0;
        shell_icon(&format!("shell:AppsFolder\\{aumid}"), size)
    }

    /// Display name of a Store app such as `Microsoft.WindowsStore_8wekyb3d8bbwe`.
    pub fn app_display_name(key: &str) -> Option<String> {
        if key.ends_with(".exe") {
            return None;
        }
        package_app(key).map(|p| p.1).filter(|n| !n.trim().is_empty())
    }

    fn com_init() {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
        thread_local!(static INIT: () = unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); });
        INIT.with(|_| ());
    }

    /// First app entry (AUMID, display name) of an installed package family.
    fn package_app(family: &str) -> Option<(String, String)> {
        use windows::Management::Deployment::PackageManager;
        if !family.contains('_') || family.contains(['\\', '/', ':']) {
            return None;
        }
        com_init();
        let pm = PackageManager::new().ok()?;
        let pkgs = pm.FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family)).ok()?;
        for pkg in pkgs {
            let fallback = pkg.DisplayName().map(|s| s.to_string()).unwrap_or_default();
            let Ok(entries) = pkg.GetAppListEntries() else { continue };
            if let Some(e) = entries.into_iter().next() {
                let aumid = e.AppUserModelId().ok()?.to_string();
                let name = e.DisplayInfo().and_then(|d| d.DisplayName()).map(|s| s.to_string()).unwrap_or(fallback);
                return Some((aumid, name));
            }
            if !fallback.is_empty() {
                return Some((format!("{family}!App"), fallback));
            }
        }
        None
    }

    /// The icon Explorer / Start show for a file or shell item, with alpha.
    fn shell_icon(item: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
        use windows::Win32::Foundation::SIZE;
        use windows::Win32::Graphics::Gdi::DeleteObject;
        use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY};
        com_init();
        unsafe {
            let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(item), None).ok()?;
            let bmp = f.GetImage(SIZE { cx: size as i32, cy: size as i32 }, SIIGBF_ICONONLY).ok()?;
            let out = dib(bmp).map(|(w, h, mut px)| {
                for p in px.chunks_exact_mut(4) {
                    p.swap(0, 2);
                }
                (w, h, px)
            });
            let _ = DeleteObject(bmp.into());
            out.filter(|(_, _, px)| px.chunks_exact(4).any(|p| p[3] != 0))
        }
    }

    /// The blank "application" icon Windows uses for exes without one; a letter
    /// avatar tells those apps apart better.
    fn is_generic_exe_icon(icon: &(u32, u32, Vec<u8>)) -> bool {
        use std::sync::OnceLock;
        static GENERIC: OnceLock<Option<Vec<u8>>> = OnceLock::new();
        let generic = GENERIC.get_or_init(|| {
            // An .exe without resources gets exactly the shell's default icon.
            let probe = std::env::temp_dir().join("dw-noicon.exe");
            if !probe.exists() {
                let _ = std::fs::write(&probe, b"MZ");
            }
            shell_icon(&probe.to_string_lossy(), icon.0).map(|i| i.2)
        });
        generic.as_ref().is_some_and(|g| g == &icon.2)
    }

    fn sibling_icon(key: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
        const STOP: [&str; 9] =
            ["program files", "program files (x86)", "windows", "users", "appdata", "local", "roaming", "programs", "programdata"];
        let path = std::path::Path::new(key);
        let stem: String = path.file_stem()?.to_string_lossy().chars().take(3).collect();
        for dir in path.ancestors().skip(1).take(3) {
            let name = dir.file_name().map(|n| n.to_string_lossy().to_lowercase());
            // Never scan drive roots or shared folders such as C:\Program Files.
            if name.as_deref().is_none_or(|n| STOP.contains(&n) || n == "system32" || n == "syswow64") {
                break;
            }
            let Ok(rd) = std::fs::read_dir(dir) else { continue };
            let mut exes: Vec<_> = rd
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe")) && p != path)
                .collect();
            exes.sort_by_key(|p| {
                let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
                (!n.starts_with(&stem), n.contains("unins") || n.contains("update") || n.contains("crash"), n)
            });
            if let Some(icon) = exes.iter().take(8).find_map(|p| extract_icon(&p.to_string_lossy(), size)) {
                return Some(icon);
            }
        }
        None
    }

    fn extract_icon(file: &str, size: u32) -> Option<(u32, u32, Vec<u8>)> {
        use windows::Win32::Graphics::Gdi::DeleteObject;
        use windows::Win32::UI::Shell::SHDefExtractIconW;
        use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
        unsafe {
            let mut icon = HICON::default();
            SHDefExtractIconW(&HSTRING::from(file), 0, 0, Some(&mut icon), None, size).ok().ok()?;
            if icon.is_invalid() {
                return None;
            }
            let mut info = ICONINFO::default();
            let mut out = None;
            if GetIconInfo(icon, &mut info).is_ok() {
                if !info.hbmColor.is_invalid() {
                    out = dib(info.hbmColor).map(|(w, h, mut px)| {
                        for p in px.chunks_exact_mut(4) {
                            p.swap(0, 2);
                        }
                        // Old icons carry no alpha channel; take transparency from the mask.
                        if px.chunks_exact(4).all(|p| p[3] == 0) {
                            let mask = dib(info.hbmMask).filter(|m| m.0 == w && m.1 == h).map(|m| m.2);
                            for (i, p) in px.chunks_exact_mut(4).enumerate() {
                                p[3] = match &mask {
                                    Some(m) if m[i * 4] != 0 => 0,
                                    _ => 255,
                                };
                            }
                        }
                        (w, h, px)
                    });
                    let _ = DeleteObject(info.hbmColor.into());
                }
                if !info.hbmMask.is_invalid() {
                    let _ = DeleteObject(info.hbmMask.into());
                }
            }
            let _ = DestroyIcon(icon);
            out
        }
    }

    /// Top-down 32-bit BGRA pixels of a bitmap.
    unsafe fn dib(bmp: windows::Win32::Graphics::Gdi::HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
        use windows::Win32::Graphics::Gdi::*;
        let mut bm = BITMAP::default();
        if GetObjectW(bmp.into(), size_of::<BITMAP>() as i32, Some(std::ptr::from_mut(&mut bm).cast())) == 0 {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight);
        if w <= 0 || h <= 0 || w > 256 || h > 256 {
            return None;
        }
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut px = vec![0u8; (w * h * 4) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, bmp, 0, h as u32, Some(px.as_mut_ptr().cast()), &mut bi, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        (n != 0).then_some((w as u32, h as u32, px))
    }

    pub fn pin(w: &winit::window::Window) {
        use winit::platform::windows::WindowExtWindows;
        w.set_skip_taskbar(true);
        w.set_window_level(winit::window::WindowLevel::AlwaysOnBottom);
        // Owning the widget by the desktop (Progman) keeps it visible on "Show desktop" (Win+D).
        let Ok(h) = w.window_handle() else { return };
        let RawWindowHandle::Win32(h) = h.as_raw() else { return };
        unsafe {
            if let Ok(progman) = FindWindowW(&HSTRING::from("Progman"), None) {
                SetWindowLongPtrW(HWND(h.hwnd.get() as _), GWLP_HWNDPARENT, progman.0 as isize);
            }
        }
    }
}

#[cfg(unix)]
mod imp {
    use super::*;
    use std::process::{Command, Stdio};

    fn out(cmd: &str, args: &[&str]) -> Option<String> {
        let o = Command::new(cmd).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
        o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
    }

    /// The way this session reports its focused window, detected once.
    #[cfg(not(target_os = "macos"))]
    #[derive(Clone, Copy, PartialEq)]
    enum Fg {
        X11,
        Hyprland,
        Sway,
        Kde,
        None,
    }

    #[cfg(not(target_os = "macos"))]
    fn fg_backend() -> Fg {
        static B: std::sync::OnceLock<Fg> = std::sync::OnceLock::new();
        *B.get_or_init(|| {
            let has = |k: &str| std::env::var_os(k).is_some_and(|v| !v.is_empty());
            if has("HYPRLAND_INSTANCE_SIGNATURE") {
                Fg::Hyprland
            } else if has("SWAYSOCK") {
                Fg::Sway
            } else if has("WAYLAND_DISPLAY") {
                let kde = std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_ascii_uppercase().contains("KDE"));
                if kde && out("kdotool", &["getactivewindow"]).is_some() {
                    Fg::Kde
                } else {
                    Fg::None
                }
            } else if has("DISPLAY") {
                Fg::X11
            } else {
                Fg::None
            }
        })
    }

    #[cfg(not(target_os = "macos"))]
    pub fn foreground_supported() -> bool {
        fg_backend() != Fg::None
    }

    #[cfg(target_os = "macos")]
    pub fn foreground_supported() -> bool {
        true
    }

    /// X11 via xprop; on Wayland via hyprctl (Hyprland), swaymsg (Sway) or kdotool (KDE).
    #[cfg(not(target_os = "macos"))]
    pub fn foreground_pid() -> Option<u32> {
        match fg_backend() {
            Fg::X11 => {
                let root = out("xprop", &["-root", "_NET_ACTIVE_WINDOW"])?;
                let id = root.split_whitespace().last()?.trim_end_matches(',').to_string();
                if id == "0x0" {
                    return None;
                }
                let p = out("xprop", &["-id", &id, "_NET_WM_PID"])?;
                p.rsplit('=').next()?.trim().parse().ok()
            }
            Fg::Hyprland => {
                let v: serde_json::Value = serde_json::from_str(&out("hyprctl", &["activewindow", "-j"])?).ok()?;
                pid_of(&v)
            }
            Fg::Sway => {
                let v: serde_json::Value = serde_json::from_str(&out("swaymsg", &["-t", "get_tree", "-r"])?).ok()?;
                sway_focused(&v)
            }
            Fg::Kde => out("kdotool", &["getactivewindow", "getwindowpid"])?.trim().parse().ok(),
            Fg::None => None,
        }
    }

    #[cfg(not(target_os = "macos"))]
    fn pid_of(v: &serde_json::Value) -> Option<u32> {
        v.get("pid")?.as_u64().filter(|&p| p > 0).and_then(|p| u32::try_from(p).ok())
    }

    #[cfg(not(target_os = "macos"))]
    fn sway_focused(v: &serde_json::Value) -> Option<u32> {
        if v.get("focused").and_then(|f| f.as_bool()) == Some(true) {
            if let Some(p) = pid_of(v) {
                return Some(p);
            }
        }
        ["nodes", "floating_nodes"].iter().filter_map(|k| v.get(*k)?.as_array()).flatten().find_map(sway_focused)
    }

    #[cfg(all(test, not(target_os = "macos")))]
    mod tests {
        #[test]
        fn sway_tree() {
            let v: serde_json::Value = serde_json::from_str(
                r#"{"focused":false,"nodes":[{"focused":false,"nodes":[{"focused":false,"pid":5}],
                "floating_nodes":[{"focused":true,"pid":42}]}]}"#,
            )
            .unwrap();
            assert_eq!(super::sway_focused(&v), Some(42));
            assert_eq!(super::pid_of(&serde_json::json!({})), None);
        }
    }

    #[cfg(target_os = "macos")]
    pub fn foreground_pid() -> Option<u32> {
        let asn = out("lsappinfo", &["front"])?;
        let info = out("lsappinfo", &["info", "-only", "pid", asn.trim()])?;
        info.rsplit('=').next()?.trim().parse().ok()
    }

    pub fn set_autostart(on: bool) -> anyhow::Result<()> {
        let home = std::path::PathBuf::from(std::env::var_os("HOME").ok_or_else(|| anyhow::anyhow!("HOME not set"))?);
        #[cfg(target_os = "macos")]
        let (path, body) = (
            home.join("Library/LaunchAgents/io.github.muh-asad-habib.datawatch.ui.plist"),
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>io.github.muh-asad-habib.datawatch.ui</string>
  <key>ProgramArguments</key><array><string>{}</string><string>--background</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#,
                exe()
            ),
        );
        #[cfg(not(target_os = "macos"))]
        let (path, body) = (
            std::env::var_os("XDG_CONFIG_HOME")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| home.join(".config"))
                .join("autostart/data-watch.desktop"),
            format!(
                "[Desktop Entry]\nType=Application\nName=Data Watch\nExec=\"{}\" --background\nIcon=data-watch\nX-GNOME-Autostart-enabled=true\nNoDisplay=true\n",
                exe()
            ),
        );
        if on {
            if let Some(d) = path.parent() {
                std::fs::create_dir_all(d)?;
            }
            std::fs::write(path, body)?;
        } else if path.exists() {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn pin(w: &winit::window::Window) {
        w.set_window_level(winit::window::WindowLevel::AlwaysOnBottom);
    }

    /// Icons are only extracted on Windows; other systems use letter avatars.
    pub fn app_icon(_key: &str, _size: u32) -> Option<(u32, u32, Vec<u8>)> {
        None
    }

    pub fn app_display_name(_key: &str) -> Option<String> {
        None
    }

    #[cfg(target_os = "macos")]
    pub fn system_dark() -> Option<bool> {
        // Prints "Dark" in dark mode and fails (no key) in light mode.
        Some(out("defaults", &["read", "-g", "AppleInterfaceStyle"]).is_some_and(|s| s.trim() == "Dark"))
    }

    #[cfg(not(target_os = "macos"))]
    pub fn system_dark() -> Option<bool> {
        let get = |k: &str| out("gsettings", &["get", "org.gnome.desktop.interface", k]);
        if let Some(s) = get("color-scheme") {
            if s.contains("dark") {
                return Some(true);
            }
        }
        get("gtk-theme").map(|s| s.to_ascii_lowercase().contains("dark"))
    }
}

pub use imp::{app_display_name, app_icon, foreground_pid, foreground_supported, pin, set_autostart, system_dark};

/// How often (in 2 s ticks) the system theme is re-read; elsewhere it spawns a process.
pub const THEME_POLL_TICKS: u64 = if cfg!(windows) { 1 } else { 15 };
