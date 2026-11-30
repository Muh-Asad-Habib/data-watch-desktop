<div align="center">

[English](README.md) · **Bahasa Indonesia**

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.png">
  <img alt="Data Watch Desktop" src="docs/banner-light.png" width="100%">
</picture>

# Data Watch Desktop

**Lihat aplikasi mana yang memakai data Anda, dan lewat Wi-Fi, LAN, tethering atau VPN apa.**

[![Release](https://img.shields.io/github/v/release/Muh-Asad-Habib/data-watch-desktop?style=flat-square&color=2F6BFF&label=Rilis)](../../releases/latest)
[![Downloads](https://img.shields.io/github/downloads/Muh-Asad-Habib/data-watch-desktop/total?style=flat-square&color=2F6BFF&label=Unduhan&cacheSeconds=3600)](../../releases)
[![Platforms](https://img.shields.io/badge/Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-64--bit-0F172A?style=flat-square)](#unduh)
[![Rust](https://img.shields.io/badge/Rust-Slint-DEA584?style=flat-square&logo=rust&logoColor=black)](https://slint.dev)
[![License](https://img.shields.io/badge/Lisensi-MIT-22C55E?style=flat-square)](LICENSE)

<a href="https://github.com/Muh-Asad-Habib/data-watch-desktop/releases/latest"><img alt="Unduh" src="https://img.shields.io/badge/Unduh-Windows%20%C2%B7%20Linux%20%C2%B7%20macOS-2F6BFF?style=for-the-badge&logo=github&logoColor=white" height="44"></a>

<sub>Pendamping desktop untuk <a href="https://github.com/Muh-Asad-Habib/data-usage-widget/blob/main/README.id.md">Data Watch untuk Android</a>.</sub>

</div>

---

## Yang baru di v0.3.0

- **Unduhan jelas per sistem:** Windows, Linux (x64 dan ARM64) dan macOS (Apple Silicon dan Intel), masing-masing dengan nama file sendiri.
- **Ikon aplikasi lebih tajam** (48 px), dengan cadangan dari program utama aplikasi, serta ikon rapi untuk *Sistem* dan *Lainnya*.
- **Tidak ada yang terpotong:** label jaringan seperti *Tethering/Seluler* kini muat.
- **Installer Windows diperbaiki** (tidak ada di v0.2.0).

<details>
<summary><b>v0.2.0</b></summary>

- Riwayat diimpor sekali dari OS (Windows *Penggunaan data* ~60 hari per aplikasi dan Wi-Fi; Linux vnStat).
- Ikon aplikasi, daftar ringkas dengan *Lihat semua*, 10 bahasa, tema terang/gelap, dashboard dan widget baru.
</details>

[Semua perubahan](../../releases)

## Kenapa Data Watch?

| 🔎 Per aplikasi, per jaringan | 🪶 Sangat ringan | 🔒 Privat |
|---|---|---|
| Unduh, unggah dan pemakaian latar untuk tiap aplikasi, dipisah per nama Wi-Fi, LAN, tethering atau VPN. | Service Rust native sekitar **4 MB RAM**, dan UI tanpa mesin browser. | Offline. Satu file SQLite lokal. Tanpa akun, tanpa cloud, tanpa analitik. |

## Tangkapan layar

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/overview-id-dark.png">
  <img alt="Ringkasan" src="docs/overview-id-light.png" width="85%">
</picture>

<sub>Tangkapan layar memakai data contoh dan mengikuti tema GitHub Anda: ganti ke mode gelap untuk melihat tema gelap.</sub>

</div>

| | |
|---|---|
| **Aplikasi**<br>Ikon asli aplikasi, ↓/↑, pemakaian latar dan jaringan yang dipakai tiap aplikasi. Teratas dulu, *Lihat semua* untuk sisanya. | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/apps-id-dark.png"><img alt="Aplikasi" src="docs/apps-id-light.png"></picture> |
| **Jaringan**<br>Tiap SSID Wi-Fi, LAN, VPN dan tethering terpisah. Bisa diganti nama. | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/networks-id-dark.png"><img alt="Jaringan" src="docs/networks-id-light.png"></picture> |
| **Widget (opsional)**<br>Total hari ini, kecepatan langsung dan jaringan saat ini. Mati secara bawaan; nyalakan dari tray. | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/widget-id-dark.png"><img alt="Widget" src="docs/widget-id-light.png" width="300"></picture> |

## Fitur

- 📅 **Riwayat:** hari mana saja dalam 90 hari terakhir, atau 7 / 30 / 90 hari dan bulan ini.
- 🗂️ **Impor riwayat OS:** mengisi hari sebelum instalasi dari catatan sistem sendiri.
- 🌗 **Tema:** ikuti sistem, terang atau gelap.
- 🌍 **10 bahasa:** English, Bahasa Indonesia, Bahasa Melayu, Español, Português, Français, Deutsch, Русский, 简体中文, 日本語.
- 🚀 **Autostart dan tray**, 🧹 **bersih otomatis** (data lebih dari 90 hari dihapus).

## Unduh

Pilih file sesuai sistem Anda di [**Releases**](../../releases/latest):

| Sistem | File | Pasang |
|---|---|---|
| 🪟 **Windows 10/11** (64-bit) | `DataWatch-x.y.z-Windows-x64-Setup.exe` | Jalankan dan izinkan admin sekali. |
| 🐧 **Linux** (PC 64-bit) | `DataWatch-x.y.z-Linux-x64.tar.gz` | lihat di bawah |
| 🐧 **Linux ARM64** (Raspberry Pi 4/5, laptop ARM) | `DataWatch-x.y.z-Linux-ARM64.tar.gz` | lihat di bawah |
| 🍎 **macOS Apple Silicon** (M1–M4) | `DataWatch-x.y.z-macOS-AppleSilicon.tar.gz` | lihat di bawah |
| 🍎 **macOS Intel** | `DataWatch-x.y.z-macOS-Intel.tar.gz` | lihat di bawah |

Linux dan macOS:

```sh
tar xzf DataWatch-*.tar.gz && cd DataWatch-* && sudo ./install.sh
```

Hapus dengan `sudo ./install.sh --uninstall`, atau di Windows lewat *Aplikasi & fitur*.

> [!TIP]
> Tidak tahu jenis Mac Anda? Buka  → *Tentang Mac Ini*: **Chip** berarti Apple Silicon, **Prosesor … Intel** berarti Intel.<br>
> Di Linux, pasang **vnStat** (`sudo apt install vnstat`) agar riwayat lama ikut diimpor.

## Izin

| Izin | Alasan | Wajib |
|---|---|---|
| Admin / root (sekali) | Memasang service perekam kecil; penghitung jaringan per aplikasi hanya tersedia untuk proses ber-hak tinggi. | Ya |
| Lokasi (macOS saja) | macOS terbaru menyembunyikan nama Wi-Fi tanpa izin ini. | Opsional |
| Internet | Tidak dipakai. Data Watch tidak membuat koneksi; service hanya mendengar di `127.0.0.1`. | Tidak |

## Cara kerja

| OS | Trafik per aplikasi | Nama jaringan | Riwayat lama |
|---|---|---|---|
| **Windows** | Event kernel ETW | WLAN API | Windows *Penggunaan data*, ~60 hari, per aplikasi dan Wi-Fi/LAN |
| **Linux** | `sock_diag` | NetworkManager / `iw` | vnStat, per interface |
| **macOS** | `nettop` | `networksetup` / `ipconfig` | tidak tersedia |

## FAQ

<details>
<summary><b>Apakah membuat PC lambat?</b></summary>

Tidak. Service memakai sekitar 4 MB RAM. Saat jendela ditutup, UI memakai sekitar 5 MB memori privat; memori jendela dibebaskan saat ditutup.
</details>

<details>
<summary><b>Angkanya sedikit beda dengan Pengaturan Windows.</b></summary>

Keduanya menghitung di lapisan berbeda. Data Watch menghitung paket langsung per proses; hari yang diimpor memakai angka Windows apa adanya.
</details>

<details>
<summary><b>Hari-hari lama kosong setelah instalasi.</b></summary>

Impor berjalan sekali di latar dan butuh beberapa menit di Windows. Jalankan <code>data-watch-daemon import-history --force</code> (admin) untuk mencoba lagi. macOS tidak menyimpan riwayat untuk diimpor.
</details>

<details>
<summary><b>Keterbatasan?</b></summary>

Di Linux, aplikasi aktif hanya terdeteksi di X11. Di macOS, trafik dihitung ke interface bawaan saat itu.
</details>

## Build dari source

```sh
cargo build --release -p data-watch -p data-watch-daemon
sudo target/release/data-watch-daemon install   # Windows: terminal admin
target/release/data-watch
```

Linux butuh `libfontconfig1-dev libxkbcommon-dev libdbus-1-dev`.

## Lisensi

[MIT](LICENSE). UI dibuat dengan [Slint](https://slint.dev) di bawah lisensi bebas royalti.
