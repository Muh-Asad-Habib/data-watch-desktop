//! Installs the daemon as a system service on each OS.

use std::path::PathBuf;

use anyhow::{Context, Result};

pub const NAME: &str = "DataWatch";

fn exe() -> Result<PathBuf> {
    std::env::current_exe().context("cannot locate own executable")
}

#[cfg(windows)]
pub use self::windows::*;

#[cfg(windows)]
mod windows {
    use std::ffi::OsString;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::Duration;

    use anyhow::Result;
    use windows_service::service::{
        ServiceAccess, ServiceControl, ServiceControlAccept, ServiceErrorControl, ServiceExitCode, ServiceInfo,
        ServiceStartType, ServiceState, ServiceStatus, ServiceType,
    };
    use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
    use windows_service::{define_windows_service, service_dispatcher};

    use super::{exe, NAME};

    pub fn install() -> Result<()> {
        let m = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)?;
        let info = ServiceInfo {
            name: NAME.into(),
            display_name: "Data Watch".into(),
            service_type: ServiceType::OWN_PROCESS,
            start_type: ServiceStartType::AutoStart,
            error_control: ServiceErrorControl::Normal,
            executable_path: exe()?,
            launch_arguments: vec![OsString::from("service")],
            dependencies: vec![],
            account_name: None,
            account_password: None,
        };
        let svc = match m.create_service(&info, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START | ServiceAccess::QUERY_STATUS) {
            Ok(s) => s,
            Err(_) => {
                let s = m.open_service(NAME, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START | ServiceAccess::QUERY_STATUS)?;
                s.change_config(&info)?;
                s
            }
        };
        svc.set_description("Records per-app data usage for each Wi-Fi, LAN and tethered network.")?;
        if svc.query_status()?.current_state != ServiceState::Running {
            svc.start::<&str>(&[])?;
        }
        Ok(())
    }

    pub fn uninstall() -> Result<()> {
        let m = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?;
        let svc = m.open_service(NAME, ServiceAccess::STOP | ServiceAccess::DELETE | ServiceAccess::QUERY_STATUS)?;
        if svc.query_status()?.current_state != ServiceState::Stopped {
            let _ = svc.stop();
            for _ in 0..20 {
                if svc.query_status()?.current_state == ServiceState::Stopped {
                    break;
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        svc.delete()?;
        Ok(())
    }

    define_windows_service!(ffi_service_main, service_main);

    pub fn dispatch() -> Result<()> {
        service_dispatcher::start(NAME, ffi_service_main)?;
        Ok(())
    }

    fn service_main(_args: Vec<OsString>) {
        if let Err(e) = run_service() {
            log::error!("service failed: {e:#}");
        }
    }

    fn run_service() -> Result<()> {
        let stop = Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        let handle = service_control_handler::register(NAME, move |c| match c {
            ServiceControl::Stop | ServiceControl::Shutdown | ServiceControl::Preshutdown => {
                s.store(true, Ordering::Relaxed);
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            _ => ServiceControlHandlerResult::NotImplemented,
        })?;
        let status = |state, accept| ServiceStatus {
            service_type: ServiceType::OWN_PROCESS,
            current_state: state,
            controls_accepted: accept,
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: 0,
            wait_hint: Duration::from_secs(5),
            process_id: None,
        };
        handle.set_service_status(status(ServiceState::Running, ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN))?;
        let r = crate::serve(&stop);
        handle.set_service_status(status(ServiceState::Stopped, ServiceControlAccept::empty()))?;
        r
    }
}

#[cfg(target_os = "linux")]
mod unit {
    pub const PATH: &str = "/etc/systemd/system/data-watch.service";
}

#[cfg(target_os = "linux")]
pub fn install() -> Result<()> {
    // The daemon needs /proc/*/fd, netlink sock_diag (CAP_NET_ADMIN) and D-Bus for nmcli,
    // so only sandboxing that leaves those alone is applied.
    let unit = format!(
        "[Unit]\nDescription=Data Watch usage recorder\nAfter=network.target\n\n\
         [Service]\nExecStart={} run\nRestart=on-failure\nRestartSec=5\nNice=10\nMemoryMax=64M\n\
         UMask=0077\nStateDirectory=data-watch\nStateDirectoryMode=0700\n\
         NoNewPrivileges=yes\nProtectSystem=strict\nProtectHome=read-only\nPrivateTmp=yes\n\
         ProtectControlGroups=yes\nProtectKernelModules=yes\nProtectKernelTunables=yes\n\
         RestrictSUIDSGID=yes\nLockPersonality=yes\nRestrictRealtime=yes\n\n\
         [Install]\nWantedBy=multi-user.target\n",
        exe()?.display()
    );
    std::fs::write(unit::PATH, unit).context("writing systemd unit (run with sudo)")?;
    sh("systemctl", &["daemon-reload"])?;
    sh("systemctl", &["enable", "data-watch.service"])?;
    // Restart rather than start so an upgrade picks up the new binary and unit.
    sh("systemctl", &["restart", "data-watch.service"])
}

#[cfg(target_os = "linux")]
pub fn uninstall() -> Result<()> {
    let _ = sh("systemctl", &["disable", "--now", "data-watch.service"]);
    let _ = std::fs::remove_file(unit::PATH);
    sh("systemctl", &["daemon-reload"])
}

#[cfg(target_os = "macos")]
const PLIST: &str = "/Library/LaunchDaemons/io.github.muh-asad-habib.datawatch.plist";

#[cfg(target_os = "macos")]
pub fn install() -> Result<()> {
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>io.github.muh-asad-habib.datawatch</string>
  <key>ProgramArguments</key><array><string>{}</string><string>run</string></array>
  <key>RunAtLoad</key><true/>
  <key>KeepAlive</key><true/>
  <key>ProcessType</key><string>Background</string>
</dict>
</plist>
"#,
        exe()?.display()
    );
    let _ = sh("launchctl", &["bootout", "system", PLIST]);
    std::fs::write(PLIST, plist).context("writing LaunchDaemon (run with sudo)")?;
    sh("launchctl", &["bootstrap", "system", PLIST])
}

#[cfg(target_os = "macos")]
pub fn uninstall() -> Result<()> {
    let _ = sh("launchctl", &["bootout", "system", PLIST]);
    let _ = std::fs::remove_file(PLIST);
    Ok(())
}

#[cfg(unix)]
fn sh(cmd: &str, args: &[&str]) -> Result<()> {
    let st = std::process::Command::new(cmd).args(args).status().with_context(|| format!("running {cmd}"))?;
    anyhow::ensure!(st.success(), "{cmd} {} failed", args.join(" "));
    Ok(())
}
