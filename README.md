# Data Watch Desktop

Records **how much data each app uses on each network** (Wi‑Fi by SSID, Ethernet/LAN, phone tethering, VPN, …) on **Windows, Linux and macOS**. A desktop companion to the Data Watch Android app.

*Bahasa Indonesia: [lihat di bawah](#bahasa-indonesia).*

## Features

- Per-app upload/download, split by network (each Wi‑Fi SSID separately, LAN, tether, VPN, other).
- Foreground vs. background usage per app.
- Overview chart (today / 7 days / 30 days), top apps, per-network totals; rename networks.
- Small pinned desktop widget (today's total + live speed) and a tray icon.
- English and Indonesian UI (follows the system language and can be switched in Settings).
- Starts with the system; all data stays on your computer (SQLite).

## Low memory by design

| Part | What it does | Typical RAM (Windows, measured) |
|---|---|---|
| `data-watch-daemon` | privileged service that records usage | ~8 MB working set / ~2.5 MB private |
| `data-watch` (widget + tray) | UI with the main window closed | ~18 MB working set / ~4.5 MB private |
| `data-watch` (main window open) | dashboard | ~23 MB working set / ~10 MB private |

Both are written in Rust. The UI uses [Slint](https://slint.dev) with its software renderer (no browser engine, no GPU context), and the main window is destroyed when closed so its memory is returned.

## Install

Download from [Releases](../../releases).

- **Windows:** run `DataWatch-x.y.z-windows-x64-setup.exe` (admin rights are needed to install the recording service).
- **Linux / macOS:** extract the `.tar.gz` and run `sudo ./install.sh`. Remove with `sudo ./install.sh --uninstall`.
  macOS builds are not notarized; the installer clears the quarantine flag.

## How it works

| OS | Traffic per process | Network detection |
|---|---|---|
| Windows | ETW kernel network events | WLAN API (SSID), adapter type |
| Linux | `sock_diag` TCP socket counters (UDP counted as "other") | NetworkManager / `iw`, interface type |
| macOS | `nettop` | `networksetup` / `ipconfig`, default interface |

The service listens only on `127.0.0.1` and the UI talks to it over a local JSON protocol.

### Known limitations

- Linux: the foreground app is detected on X11 only (Wayland has no public API).
- macOS: traffic is attributed to the current default interface; recent macOS versions may hide the SSID without Location permission.
- History starts when the service is first installed (no import of older OS records).

## Build from source

```sh
cargo build --release -p data-watch -p data-watch-daemon
sudo target/release/data-watch-daemon install   # Windows: run from an admin terminal
target/release/data-watch
```

Linux needs `libfontconfig1-dev libxkbcommon-dev libdbus-1-dev`.

## License

MIT. The UI is built with [Slint](https://slint.dev) under its royalty-free license.

---

## Bahasa Indonesia

Mencatat **pemakaian data per aplikasi per jaringan** (Wi‑Fi per SSID, LAN, tethering, VPN, dll.) di **Windows, Linux, dan macOS**. Pendamping aplikasi Android Data Watch.

**Fitur:** upload/download per aplikasi per jaringan, foreground vs background, grafik (hari ini / 7 hari / 30 hari), aplikasi teratas, total per jaringan, ganti nama jaringan, widget desktop kecil, ikon tray, bahasa Inggris & Indonesia, jalan otomatis saat startup, data tetap di komputer sendiri.

**RAM:** service ±8 MB, UI ±18 MB saat hanya widget/tray, ±23 MB saat jendela utama dibuka (Windows, working set).

**Instal:** unduh dari Releases.
- Windows: jalankan `...-setup.exe` (butuh admin).
- Linux/macOS: ekstrak `.tar.gz`, lalu `sudo ./install.sh`. Hapus: `sudo ./install.sh --uninstall`.

**Batasan:** di Linux, deteksi aplikasi foreground hanya di X11; di macOS trafik dihitung ke interface default dan SSID bisa tersembunyi tanpa izin Lokasi; riwayat dimulai sejak service dipasang.
