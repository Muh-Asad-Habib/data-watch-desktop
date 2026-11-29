<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.png">
  <img alt="Data Watch Desktop" src="docs/banner-light.png" width="100%">
</picture>

### See which app used your data, and on which network.

Per-app upload and download, split by **Wi-Fi SSID, Ethernet/LAN, tethering and VPN**, on **Windows, Linux and macOS**.<br>
Lightweight Rust, offline, no account, no telemetry. The desktop companion to [Data Watch for Android](https://github.com/Muh-Asad-Habib/data-usage-widget).

[![Release](https://img.shields.io/github/v/release/Muh-Asad-Habib/data-watch-desktop?style=for-the-badge&color=2563EB)](../../releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D4?style=for-the-badge&logo=windows&logoColor=white)](../../releases/latest)
[![Linux](https://img.shields.io/badge/Linux-x64-FCC624?style=for-the-badge&logo=linux&logoColor=black)](../../releases/latest)
[![macOS](https://img.shields.io/badge/macOS-arm64%20%7C%20x64-000000?style=for-the-badge&logo=apple&logoColor=white)](../../releases/latest)<br>
[![Rust](https://img.shields.io/badge/Rust-stable-DEA584?style=flat-square&logo=rust&logoColor=black)](https://www.rust-lang.org)
[![Slint](https://img.shields.io/badge/UI-Slint-2379F4?style=flat-square)](https://slint.dev)
[![License: MIT](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)](LICENSE)
[![Offline](https://img.shields.io/badge/data-stays%20on%20your%20PC-8B5CF6?style=flat-square)](#privacy)
[![Languages](https://img.shields.io/badge/languages-10-F97316?style=flat-square)](#features)

[**Download**](../../releases/latest) · [Features](#features) · [Screenshots](#screenshots) · [Install](#install) · [How it works](#how-it-works) · [FAQ](#faq) · [Bahasa Indonesia](README.id.md)

</div>

---

## What's new in v0.2.0

- **History from the operating system.** On first start the service reads the usage your OS already keeps (Windows *Settings → Network → Data usage*, about 60 days per app and per Wi-Fi; Linux **vnStat** per interface), so the charts are not empty on day one. It runs once in a separate short-lived process and only fills days before live recording started, so nothing is counted twice.
- **App icons** in the app list, read from each executable.
- **Short lists with "Show all"** for apps and networks.
- **10 languages:** English, Bahasa Indonesia, Bahasa Melayu, Español, Português, Français, Deutsch, Русский, 简体中文, 日本語.
- **Light / dark theme** that follows the system or can be set in Settings. The title bar and widget follow it too.
- Redesigned dashboard and widget.

## Why Data Watch Desktop?

<table>
<tr>
<td width="33%" valign="top">

### 🔎 Every app, every network
Not one total for the whole PC: each app gets its own download, upload and background usage, split by the exact Wi-Fi name, LAN, tether or VPN it used.

</td>
<td width="33%" valign="top">

### 🪶 Really light
A native Rust service of **about 4 MB of RAM** and a UI with no browser engine. Close the window and its memory is freed.

</td>
<td width="33%" valign="top">

### 🔒 Private by design
Everything lives in one local SQLite file. The service only listens on `127.0.0.1`. No account, no cloud, no analytics.

</td>
</tr>
</table>

## Screenshots

> Screenshots use sample data, not a real device.

<table>
<tr>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/overview-dark.png">
  <img alt="Overview" src="docs/overview-light.png">
</picture>
<br><sub><b>Overview:</b> totals, hourly or daily chart, top apps, per network type</sub>
</td>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/apps-dark.png">
  <img alt="Apps" src="docs/apps-light.png">
</picture>
<br><sub><b>Apps:</b> icons, ↓/↑, background usage and the networks each app used</sub>
</td>
</tr>
<tr>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/networks-dark.png">
  <img alt="Networks" src="docs/networks-light.png">
</picture>
<br><sub><b>Networks:</b> each SSID, LAN and VPN separately, with renaming</sub>
</td>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/widget-dark.png">
  <img alt="Widget" src="docs/widget-light.png" width="300">
</picture>
<br><sub><b>Widget (optional):</b> today's total, live speed and current network</sub>
</td>
</tr>
</table>

## Features

| | |
|---|---|
| 📊 **Per-app usage** | Download, upload and background (app not focused) usage for every process, with its real icon. |
| 📶 **Per network** | Each Wi-Fi SSID separately, Ethernet/LAN, phone tethering, VPN and other. Rename any network. |
| 📅 **History** | Browse any single day of the last 90 days (hourly chart), or 7 / 30 / 90 days and this month. Click a bar to open that day. |
| 🗂️ **OS history import** | Fills the time before installation from the system's own records (see [How it works](#how-it-works)). |
| 🪟 **Desktop widget** | Off by default. Turn it on from the tray or Settings and close it with its × button. Draggable; its position is remembered. |
| 🌗 **Theme** | Follow system, Light or Dark. |
| 🌍 **10 languages** | Follows the system language, or pick one in Settings. |
| 🚀 **Autostart and tray** | Starts with the system and stays in the tray. |
| 🧹 **Self-cleaning** | Data older than 90 days is removed automatically, so the database stays small. |

## Low memory by design

| Part | Role | RAM (Windows, measured) |
|---|---|---|
| `data-watch-daemon` | privileged service that records usage | **~4 MB** working set / ~3 MB private |
| `data-watch` (tray / widget only) | UI with the main window closed | ~18 MB working set / ~5 MB private |
| `data-watch` (window open) | dashboard | ~27 MB working set / ~11 MB private |

- Binaries are built with `opt-level = "s"`, LTO and stripping; the UI executable is about 9 MB.
- The UI uses [Slint](https://slint.dev)'s software renderer: no Chromium/WebView and no GPU context.
- The main window is destroyed when closed, so its memory is returned to the system.
- The one-time OS history import runs in a **separate child process**, so its memory is gone as soon as it finishes.

## Install

Download the file for your system from [**Releases**](../../releases/latest).

| OS | Steps |
|---|---|
| **Windows 10/11** | Run `DataWatch-x.y.z-windows-x64-setup.exe`. Admin rights are needed once, to install the recording service. |
| **Linux** | `tar xzf data-watch-*-linux-x64.tar.gz && cd data-watch-* && sudo ./install.sh` |
| **macOS** | Same as Linux with the `macos` archive. Builds are not notarized; the installer clears the quarantine flag. |

Uninstall on Linux/macOS with `sudo ./install.sh --uninstall`, or on Windows from *Apps & features*.

> [!TIP]
> On Linux, install **vnStat** (`sudo apt install vnstat`) to get older per-interface history imported on first start.

## How it works

Two processes: a small privileged **service** that records, and a **UI** that only reads. They talk over a local JSON protocol on `127.0.0.1`.

| OS | Live traffic per process | Network detection | Older history (imported once) |
|---|---|---|---|
| **Windows** | ETW kernel network events | WLAN API (SSID), adapter type | Windows data-usage records (`GetAttributedNetworkUsageAsync`): ~60 days, **per app and per Wi-Fi/LAN** |
| **Linux** | `sock_diag` TCP socket counters (UDP counted as "other") | NetworkManager / `iw`, interface type | **vnStat** daily totals, **per interface** (no per-app split) |
| **macOS** | `nettop` | `networksetup` / `ipconfig`, default interface | Not available (macOS keeps no such history) |

You can repeat the import manually at any time:

```sh
data-watch-daemon import-history --force    # Windows: admin terminal; Linux/macOS: sudo
```

### Known limitations

- **Linux:** the foreground app is detected on X11 only (Wayland has no public API). Imported vnStat history is shown as *All apps (vnStat)*.
- **macOS:** traffic is attributed to the current default interface; recent macOS versions may hide the SSID without Location permission.
- **Windows:** the OS keeps about 60 days, and the import takes a few minutes in the background on first start.

## Privacy

Data Watch Desktop makes **no internet connections**. Usage is stored in a local SQLite database (`C:\ProgramData\DataWatch` on Windows, `/var/lib/data-watch` on Linux, `/Library/Application Support/DataWatch` on macOS), and settings in your user profile.

## FAQ

<details>
<summary><b>Why does it need admin / root?</b></summary>

Per-process network counters (ETW on Windows, `sock_diag` on Linux, `nettop` on macOS) are only available to privileged processes. Only the small service runs elevated; the UI runs as you.
</details>

<details>
<summary><b>The numbers differ a little from Windows Settings.</b></summary>

Windows Settings and Data Watch count at different layers. Data Watch counts live packets per process and also splits by foreground and background. Imported days use the Windows numbers as they are.
</details>

<details>
<summary><b>The widget doesn't show.</b></summary>

It is off by default. Turn it on with <i>Show widget</i> in the tray menu or in Settings, and close it with its × button.
</details>

<details>
<summary><b>Older days are empty after installing.</b></summary>

The OS history import runs once in the background a few seconds after the service starts and takes a few minutes on Windows. If the OS returned nothing (for example on macOS, or Linux without vnStat), only live data is shown. Run <code>data-watch-daemon import-history --force</code> to try again.
</details>

## Build from source

```sh
cargo build --release -p data-watch -p data-watch-daemon
sudo target/release/data-watch-daemon install   # Windows: run from an admin terminal
target/release/data-watch
cargo test --workspace
```

Linux needs `libfontconfig1-dev libxkbcommon-dev libdbus-1-dev`.

| Crate | Purpose |
|---|---|
| `crates/core` | data model and SQLite store |
| `crates/ipc` | local JSON protocol |
| `crates/collector` | per-OS traffic, network and history collectors |
| `crates/daemon` | the recording service |
| `app` | Slint UI, tray and widget |

## License

[MIT](LICENSE). The UI is built with [Slint](https://slint.dev) under its royalty-free license.
