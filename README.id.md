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

## Yang baru di v0.5.1

- **Trafik per aplikasi lebih akurat di Linux:** byte unduhan singkat (mis. `curl`) tidak lagi hilang ke *Other* saat koneksi ditutup.
- **Pemisahan foreground/background di Wayland:** kini mendukung Hyprland, Sway dan KDE Plasma (dengan `kdotool`); halaman Aplikasi memberi tahu bila sesi tidak mendukung.
- **Daemon Linux lebih aman:** hanya melayani pengguna yang login (atau root), melayani beberapa koneksi sekaligus, data dibuat privat (folder 0700, file 0600) dan berjalan di sandbox systemd yang diperketat.
- **Pemberitahuan autostart:** banner sekali tampil menjelaskan Data Watch berjalan saat sistem menyala, dengan tombol untuk mematikannya.
- Setiap rilis kini menyertakan file `SHA256SUMS`.

<details>
<summary><b>v0.5.0</b></summary>

- **Deteksi hotspot:** hotspot HP dan tethering USB/Bluetooth (mis. Galaxy S25) dikenali di Windows, Linux dan macOS.
- **Warna beda tiap jenis jaringan:** Wi-Fi biru, LAN hijau, seluler oranye, hotspot merah muda, VPN ungu.
- **Grafik interaktif dan kartu KPI baru** dengan ikon, efek hover dan tooltip.
- **25 bahasa**, termasuk Arab, Persia, Urdu dan Ibrani (kanan-ke-kiri) dengan tata letak dicerminkan penuh.
- **Ikon aplikasi asli dari sistem**, dengan avatar inisial berwarna bila aplikasi tidak punya ikon.
- **Rapi di jendela kecil:** header dan baris jaringan menyesuaikan, tidak ada yang terpotong; lencana di Tentang tidak terpotong lagi.
- Logo baru.
</details>

<details>
<summary><b>v0.4.0</b></summary>

- **Dashboard didesain ulang:** palet warna lebih kalem diambil dari logo, dengan tema terang dan gelap yang serasi.
- **Tampilan pemakaian lebih jelas:** grafik unduh/unggah bertumpuk dengan tooltip, kartu sama besar, efek arahkan/tekan mouse lebih halus.
- **Halaman Tentang lebih bagus** dengan lencana Slint lebih kecil.
- **Label tethering diperbaiki:** chip *Tethering/Seluler* kini tampil benar.
</details>

<details>
<summary><b>v0.3.0</b></summary>

- **Unduhan jelas per sistem:** setup Windows, installer `.pkg` macOS (Apple Silicon dan Intel) dan paket Linux siap pasang untuk Debian/Ubuntu, Fedora/openSUSE, Arch/CachyOS dan distro lain (x64 dan ARM64), plus arsip `.tar.gz` untuk pasang manual.
- **Ikon aplikasi lebih tajam** (48 px), dengan cadangan dari program utama aplikasi, serta ikon rapi untuk *Sistem* dan *Lainnya*.
- **Tidak ada yang terpotong:** label jaringan seperti *Tethering/Seluler* kini muat.
- **Installer Windows diperbaiki** (tidak ada di v0.2.0).
</details>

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
- 🌍 **25 bahasa:** English, Bahasa Indonesia, Bahasa Melayu, Español, Português, Français, Deutsch, Русский, 简体中文, 日本語, العربية, فارسی, اردو, עברית, हिन्दी, বাংলা, 한국어, Türkçe, Italiano, Tiếng Việt, ไทย, Polski, Українська, Nederlands, Filipino. Bahasa kanan-ke-kiri memakai tata letak cermin.
- 🚀 **Autostart dan tray**, 🧹 **bersih otomatis** (data lebih dari 90 hari dihapus).

## Unduh

Pilih file sesuai sistem Anda di [**Releases**](../../releases/latest):

| Sistem | File | Pasang |
|---|---|---|
| 🪟 **Windows 10/11** (64-bit) | `…-Windows-x64-Setup.exe` | Jalankan dan izinkan admin sekali. |
| 🍎 **macOS Apple Silicon** (M1–M4) | `…-macOS-AppleSilicon.pkg` | Buka dan ikuti installer. |
| 🍎 **macOS Intel** | `…-macOS-Intel.pkg` | Buka dan ikuti installer. |
| 🐧 **Ubuntu / Debian / Mint / Pop!_OS / Zorin** | `…-Linux-x64.deb` | Buka, atau `sudo apt install ./DataWatch-*.deb` |
| 🐧 **Fedora / openSUSE / RHEL / Rocky** | `…-Linux-x64.rpm` | Buka, atau `sudo dnf install ./DataWatch-*.rpm` |
| 🐧 **Arch / CachyOS / Manjaro / EndeavourOS / Garuda** | `…-Linux-x64.pkg.tar.zst` | `sudo pacman -U DataWatch-*.pkg.tar.zst` |
| 🐧 **Linux lain** (distro apa pun dengan systemd) | `…-Linux-x64.run` | `sudo sh DataWatch-*.run` |

Semua file Linux juga tersedia untuk **ARM64** (Raspberry Pi 4/5, laptop ARM). Service latar berjalan sendiri setelah dipasang.

Hapus: Windows lewat *Aplikasi & fitur* · macOS `sudo data-watch-uninstall` · Linux `sudo apt remove data-watch`, `sudo dnf remove data-watch`, `sudo pacman -R data-watch` atau `sudo sh DataWatch-*.run -- --uninstall` · pasang manual `sudo ./install.sh --uninstall` (dari folder hasil ekstrak).

### 📦 Pasang manual (`.tar.gz`)

Hanya jika installer di atas tidak bisa. Buka sesuai sistem Anda:

<details>
<summary>🐧 <b>Linux</b> (distro apa pun dengan systemd)</summary>

| CPU | File |
|---|---|
| x64 (kebanyakan PC dan laptop) | `DataWatch-x.y.z-Linux-x64.tar.gz` |
| ARM64 (Raspberry Pi 4/5, laptop ARM) | `DataWatch-x.y.z-Linux-ARM64.tar.gz` |

```sh
tar xzf DataWatch-*-Linux-*.tar.gz
cd DataWatch-*/
sudo ./install.sh
```

Buka dari menu aplikasi atau dengan `data-watch`. Hapus: `sudo ./install.sh --uninstall`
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

Buka dengan `data-watch` di Terminal. Hapus: `sudo ./install.sh --uninstall`
</details>

<details>
<summary>🪟 <b>Windows</b></summary>

Pakai Setup `.exe` di atas; tidak perlu arsip manual.
</details>

> [!TIP]
> macOS memblokir `.pkg` saat pertama dibuka? Klik kanan → *Buka*, atau *Pengaturan Sistem → Privasi & Keamanan → Tetap Buka*.<br>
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

Di Linux, aplikasi aktif terdeteksi di X11, Hyprland, Sway dan KDE Plasma Wayland (perlu `kdotool`); di desktop Wayland lain pemakaian background tetap 0. Di macOS, trafik dihitung ke interface bawaan saat itu.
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
