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

    /// X11 only (via xprop); Wayland does not expose the focused window.
    #[cfg(not(target_os = "macos"))]
    pub fn foreground_pid() -> Option<u32> {
        if std::env::var_os("DISPLAY").is_none() {
            return None;
        }
        let root = out("xprop", &["-root", "_NET_ACTIVE_WINDOW"])?;
        let id = root.split_whitespace().last()?.trim_end_matches(',').to_string();
        if id == "0x0" {
            return None;
        }
        let p = out("xprop", &["-id", &id, "_NET_WM_PID"])?;
        p.rsplit('=').next()?.trim().parse().ok()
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
}

pub use imp::{foreground_pid, pin, set_autostart};
