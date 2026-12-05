<div align="center">

**English** · [Bahasa Indonesia](README.id.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.png">
  <img alt="Data Watch Desktop" src="docs/banner-light.png" width="100%">
</picture>

# Data Watch Desktop

**See which app used your data, and on which Wi-Fi, LAN, tether or VPN.**

[![Release](https://img.shields.io/github/v/release/Muh-Asad-Habib/data-watch-desktop?style=flat-square&color=2F6BFF&label=Release)](../../releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Muh-Asad-Habib/data-watch-desktop/total?style=flat-square&color=2F6BFF&label=Downloads&cacheSeconds=3600)](../../releases)
[![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-64--bit-0F172A?style=flat-square)](#download)
[![Rust](https://img.shields.io/badge/Rust-Slint-DEA584?style=flat-square&logo=rust&logoColor=black)](https://slint.dev)
[![License](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)](LICENSE)

<a href="https://github.com/Muh-Asad-Habib/data-watch-desktop/releases/latest"><img alt="Download" src="https://img.shields.io/badge/Download-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-2F6BFF?style=for-the-badge&logo=github&logoColor=white" height="44"></a>

<sub>The desktop companion to <a href="https://github.com/Muh-Asad-Habib/data-usage-widget">Data Watch for Android</a>.</sub>

</div>

---

## What's new in v0.5.1

- **More accurate per-app traffic on Linux:** bytes of short downloads (e.g. `curl`) are no longer lost to *Other* when the connection closes.
- **Foreground/background split on Wayland:** Hyprland, Sway and KDE Plasma (with `kdotool`) are now supported; the Apps page says when the session does not support it.
- **Safer daemon on Linux:** it only answers the logged-in user (or root), serves several connections at once, keeps its data private (folder 0700, files 0600) and runs in a hardened systemd sandbox.
- **Autostart notice:** a one-time banner explains that Data Watch starts with the system, with a button to turn it off.
- Each release now ships a `SHA256SUMS` file.

<details>
<summary><b>v0.5.0</b></summary>

- **Hotspot detection:** phone hotspots and USB/Bluetooth tethering (e.g. Galaxy S25) are recognised on Windows, Linux and macOS.
- **Distinct colours per network type:** Wi-Fi blue, LAN green, cellular orange, hotspot pink, VPN purple.
- **Interactive chart and new KPI cards** with icons, hover and tooltips.
- **25 languages**, including right-to-left Arabic, Persian, Urdu and Hebrew with a fully mirrored layout.
- **Real app icons from the system**, with a colourful initial avatar when an app has none.
- **Works on small windows:** headers and network rows adapt, nothing is cut off; the About badge is no longer clipped.
- New logo.
</details>

<details>
<summary><b>v0.4.0</b></summary>

- **Redesigned dashboard:** calmer colour palette taken from the logo, with matching light and dark themes.
- **Clearer usage view:** stacked download/upload chart with tooltips, equal-sized cards and smoother hover/press effects.
- **Better About page** with a smaller Slint badge.
- **Tethering label fixed:** the *Tethering/Cellular* chip now shows correctly.
</details>

<details>
<summary><b>v0.3.0</b></summary>

- **Clear downloads per system:** Windows setup, macOS `.pkg` installer (Apple Silicon and Intel) and ready-to-install Linux packages for Debian/Ubuntu, Fedora/openSUSE, Arch/CachyOS and any other distro (x64 and ARM64), plus `.tar.gz` archives for manual install.
- **Sharper app icons** (48 px), with a fallback to the app's main program, and neat icons for *System* and *Other*.
- **Nothing cut off:** network labels such as *Tethering/Cellular* now fit.
- **Windows installer fixed** (it was missing from v0.2.0).
</details>

<details>
<summary><b>v0.2.0</b></summary>

- History imported once from the OS (Windows *Data usage* ~60 days per app and Wi-Fi; Linux vnStat).
- App icons, short lists with *Show all*, 10 languages, light/dark theme, redesigned dashboard and widget.
</details>

[Full changelog](../../releases)

## Why Data Watch?

| 🔎 Per app, per network | 🪶 Really light | 🔒 Private |
|---|---|---|
| Download, upload and background use for every app, split by the exact Wi-Fi name, LAN, tether or VPN. | A native Rust service of about **4 MB RAM**, and a UI with no browser engine. | Offline. One local SQLite file. No account, no cloud, no analytics. |

## Screenshots

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/overview-dark.png">
  <img alt="Overview" src="docs/overview-light.png" width="85%">
</picture>

<sub>Screenshots use demo data and follow your GitHub theme: switch to dark mode to see the dark theme.</sub>

</div>

| | |
|---|---|
| **Apps**<br>Real app icons, ↓/↑, background use and the networks each app used. Top apps first, *Show all* for the rest. | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/apps-dark.png"><img alt="Apps" src="docs/apps-light.png"></picture> |
| **Networks**<br>Each Wi-Fi SSID, LAN, VPN and tether separately. Rename any of them. | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/networks-dark.png"><img alt="Networks" src="docs/networks-light.png"></picture> |
| **Widget (optional)**<br>Today's total, live speed and current network. Off by default; turn it on from the tray. | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/widget-dark.png"><img alt="Widget" src="docs/widget-light.png" width="300"></picture> |

## Features

- 📅 **History:** any day of the last 90 days, or 7 / 30 / 90 days and this month.
- 🗂️ **OS history import:** fills the days before installation from the system's own records.
- 🌗 **Theme:** follow system, light or dark.
- 🌍 **25 languages:** English, Bahasa Indonesia, Bahasa Melayu, Español, Português, Français, Deutsch, Русский, 简体中文, 日本語, العربية, فارسی, اردو, עברית, हिन्दी, বাংলা, 한국어, Türkçe, Italiano, Tiếng Việt, ไทย, Polski, Українська, Nederlands, Filipino. Right-to-left languages get a mirrored layout.
- 🚀 **Autostart and tray**, 🧹 **self-cleaning** (data older than 90 days is removed).

## Download

Pick the file for your system from [**Releases**](../../releases/latest):

| System | File | Install |
|---|---|---|
| 🪟 **Windows 10/11** (64-bit) | `…-Windows-x64-Setup.exe` | Run it and allow admin once. |
| 🍎 **macOS Apple Silicon** (M1–M4) | `…-macOS-AppleSilicon.pkg` | Open it and follow the installer. |
| 🍎 **macOS Intel** | `…-macOS-Intel.pkg` | Open it and follow the installer. |
| 🐧 **Ubuntu / Debian / Mint / Pop!_OS / Zorin** | `…-Linux-x64.deb` | Open it, or `sudo apt install ./DataWatch-*.deb` |
| 🐧 **Fedora / openSUSE / RHEL / Rocky** | `…-Linux-x64.rpm` | Open it, or `sudo dnf install ./DataWatch-*.rpm` |
| 🐧 **Arch / CachyOS / Manjaro / EndeavourOS / Garuda** | `…-Linux-x64.pkg.tar.zst` | `sudo pacman -U DataWatch-*.pkg.tar.zst` |
| 🐧 **Other Linux** (any distro with systemd) | `…-Linux-x64.run` | `sudo sh DataWatch-*.run` |

Every Linux file also comes as **ARM64** (Raspberry Pi 4/5, ARM laptops). The background service starts by itself after install.

Uninstall: Windows from *Apps & features* · macOS `sudo data-watch-uninstall` · Linux `sudo apt remove data-watch`, `sudo dnf remove data-watch`, `sudo pacman -R data-watch` or `sudo sh DataWatch-*.run -- --uninstall` · manual install `sudo ./install.sh --uninstall` (from the extracted folder).

### 📦 Manual install (`.tar.gz`)

Only if the installers above don't work. Open your system:

<details>
<summary>🐧 <b>Linux</b> (any distro with systemd)</summary>

| CPU | File |
|---|---|
| x64 (most PCs and laptops) | `DataWatch-x.y.z-Linux-x64.tar.gz` |
| ARM64 (Raspberry Pi 4/5, ARM laptops) | `DataWatch-x.y.z-Linux-ARM64.tar.gz` |

```sh
tar xzf DataWatch-*-Linux-*.tar.gz
cd DataWatch-*/
sudo ./install.sh
```

Start it from the app menu or with `data-watch`. Remove: `sudo ./install.sh --uninstall`
</details>

<details>
<summary>🍎 <b>macOS</b></summary>

| Mac | File |
|---|---|
| Apple Silicon (M1–M4) | `DataWatch-x.y.z-macOS-AppleSilicon.tar.gz` |
| Intel | `DataWatch-x.y.z-macOS-Intel.tar.gz` |

```sh
tar xzf DataWatch-*-macOS-*.tar.gz
cd DataWatch-*/
sudo ./install.sh
```

Start it with `data-watch` in Terminal. Remove: `sudo ./install.sh --uninstall`
</details>

<details>
<summary>🪟 <b>Windows</b></summary>

Use the Setup `.exe` above; no manual archive is needed.
</details>

> [!TIP]
> macOS blocks the `.pkg` the first time? Right-click it → *Open*, or *System Settings → Privacy & Security → Open Anyway*.<br>
> Not sure which Mac you have? Open  → *About This Mac*: **Chip** means Apple Silicon, **Processor … Intel** means Intel.<br>
> On Linux, install **vnStat** (`sudo apt install vnstat`) to import older history.

## Permissions

| Permission | Why | Required |
|---|---|---|
| Admin / root (once) | Install the small recording service; per-app network counters are only available to privileged processes. | Yes |
| Location (macOS only) | Recent macOS hides the Wi-Fi name without it. | Optional |
| Internet | Not used. Data Watch makes no connections; the service only listens on `127.0.0.1`. | No |

## How it works

| OS | Live per-app traffic | Network name | Older history |
|---|---|---|---|
| **Windows** | ETW kernel events | WLAN API | Windows *Data usage*, ~60 days, per app and Wi-Fi/LAN |
| **Linux** | `sock_diag` | NetworkManager / `iw` | vnStat, per interface |
| **macOS** | `nettop` | `networksetup` / `ipconfig` | not available |

## FAQ

<details>
<summary><b>Does it slow my PC?</b></summary>

No. The service uses about 4 MB of RAM. With the window closed the UI uses about 5 MB private memory; the window's memory is freed when you close it.
</details>

<details>
<summary><b>The numbers differ a little from Windows Settings.</b></summary>

They count at different layers. Data Watch counts live packets per process; imported days use the Windows numbers as they are.
</details>

<details>
<summary><b>Older days are empty after installing.</b></summary>

The import runs once in the background and takes a few minutes on Windows. Run <code>data-watch-daemon import-history --force</code> (admin) to try again. macOS keeps no history to import.
</details>

<details>
<summary><b>Limitations?</b></summary>

Linux detects the foreground app on X11, Hyprland, Sway and KDE Plasma Wayland (needs `kdotool`); on other Wayland desktops background usage stays 0. macOS attributes traffic to the current default interface.
</details>

## Build from source

```sh
cargo build --release -p data-watch -p data-watch-daemon
sudo target/release/data-watch-daemon install   # Windows: admin terminal
target/release/data-watch
```

Linux needs `libfontconfig1-dev libxkbcommon-dev libdbus-1-dev`.

## License

[MIT](LICENSE). UI built with [Slint](https://slint.dev) under its royalty-free license.
