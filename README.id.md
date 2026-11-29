<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/banner-dark.png">
  <img alt="Data Watch Desktop" src="docs/banner-light.png" width="100%">
</picture>

### Lihat aplikasi mana yang memakai kuota, dan di jaringan apa.

Upload dan download per aplikasi, dipisah per **SSID Wi-Fi, Ethernet/LAN, tethering, dan VPN**, di **Windows, Linux, dan macOS**.<br>
Rust yang ringan, offline, tanpa akun, tanpa telemetri. Pendamping desktop untuk [Data Watch Android](https://github.com/Muh-Asad-Habib/data-usage-widget).

[![Release](https://img.shields.io/github/v/release/Muh-Asad-Habib/data-watch-desktop?style=for-the-badge&color=2563EB)](../../releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%2F11-0078D4?style=for-the-badge&logo=windows&logoColor=white)](../../releases/latest)
[![Linux](https://img.shields.io/badge/Linux-x64-FCC624?style=for-the-badge&logo=linux&logoColor=black)](../../releases/latest)
[![macOS](https://img.shields.io/badge/macOS-arm64%20%7C%20x64-000000?style=for-the-badge&logo=apple&logoColor=white)](../../releases/latest)<br>
[![Rust](https://img.shields.io/badge/Rust-stable-DEA584?style=flat-square&logo=rust&logoColor=black)](https://www.rust-lang.org)
[![Slint](https://img.shields.io/badge/UI-Slint-2379F4?style=flat-square)](https://slint.dev)
[![License: MIT](https://img.shields.io/badge/License-MIT-22C55E?style=flat-square)](LICENSE)
[![Offline](https://img.shields.io/badge/data-tetap%20di%20PC%20Anda-8B5CF6?style=flat-square)](#privasi)
[![Bahasa](https://img.shields.io/badge/bahasa-10-F97316?style=flat-square)](#fitur)

[**Unduh**](../../releases/latest) · [Fitur](#fitur) · [Tangkapan layar](#tangkapan-layar) · [Instalasi](#instalasi) · [Cara kerja](#cara-kerja) · [FAQ](#faq) · [English](README.md)

</div>

---

## Yang baru di v0.2.0

- **Riwayat dari sistem operasi.** Saat pertama berjalan, service membaca data pemakaian yang sudah disimpan OS (Windows *Pengaturan → Jaringan → Penggunaan data*, sekitar 60 hari per aplikasi dan per Wi-Fi; Linux **vnStat** per interface), jadi grafik tidak kosong di hari pertama. Proses ini berjalan sekali di proses terpisah yang singkat dan hanya mengisi hari sebelum perekaman langsung dimulai, sehingga tidak ada yang terhitung dua kali.
- **Ikon aplikasi** di daftar aplikasi, diambil dari tiap file executable.
- **Daftar ringkas dengan "Lihat semua"** untuk aplikasi dan jaringan.
- **10 bahasa:** English, Bahasa Indonesia, Bahasa Melayu, Español, Português, Français, Deutsch, Русский, 简体中文, 日本語.
- **Tema terang / gelap** yang mengikuti sistem atau bisa diatur di Pengaturan. Title bar dan widget ikut menyesuaikan.
- Dashboard dan widget yang didesain ulang.

## Kenapa Data Watch Desktop?

<table>
<tr>
<td width="33%" valign="top">

### 🔎 Tiap aplikasi, tiap jaringan
Bukan satu total untuk seluruh PC: tiap aplikasi punya download, upload, dan pemakaian latar belakang sendiri, dipisah per nama Wi-Fi, LAN, tether, atau VPN yang dipakai.

</td>
<td width="33%" valign="top">

### 🪶 Benar-benar ringan
Service Rust native **sekitar 4 MB RAM** dan UI tanpa mesin browser. Tutup jendelanya dan memorinya dilepas.

</td>
<td width="33%" valign="top">

### 🔒 Privat sejak awal
Semua data ada di satu file SQLite lokal. Service hanya mendengarkan di `127.0.0.1`. Tanpa akun, tanpa cloud, tanpa analitik.

</td>
</tr>
</table>

## Tangkapan layar

> Tangkapan layar memakai data contoh, bukan data perangkat asli.

<table>
<tr>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/overview-id-dark.png">
  <img alt="Ringkasan" src="docs/overview-id-light.png">
</picture>
<br><sub><b>Ringkasan:</b> total, grafik per jam atau per hari, aplikasi teratas, per jenis jaringan</sub>
</td>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/apps-id-dark.png">
  <img alt="Aplikasi" src="docs/apps-id-light.png">
</picture>
<br><sub><b>Aplikasi:</b> ikon, ↓/↑, pemakaian latar belakang, dan jaringan yang dipakai tiap aplikasi</sub>
</td>
</tr>
<tr>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/networks-id-dark.png">
  <img alt="Jaringan" src="docs/networks-id-light.png">
</picture>
<br><sub><b>Jaringan:</b> tiap SSID, LAN, dan VPN terpisah, bisa diganti nama</sub>
</td>
<td width="50%" align="center">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/widget-id-dark.png">
  <img alt="Widget" src="docs/widget-id-light.png" width="300">
</picture>
<br><sub><b>Widget (opsional):</b> total hari ini, kecepatan langsung, dan jaringan saat ini</sub>
</td>
</tr>
</table>

## Fitur

| | |
|---|---|
| 📊 **Per aplikasi** | Download, upload, dan pemakaian latar belakang (aplikasi tidak sedang difokus) untuk tiap proses, dengan ikon aslinya. |
| 📶 **Per jaringan** | Tiap SSID Wi-Fi terpisah, Ethernet/LAN, tethering HP, VPN, dan lainnya. Jaringan bisa diganti nama. |
| 📅 **Riwayat** | Lihat satu hari mana pun dalam 90 hari terakhir (grafik per jam), atau 7 / 30 / 90 hari dan bulan ini. Klik batang grafik untuk membuka hari itu. |
| 🗂️ **Impor riwayat OS** | Mengisi waktu sebelum instalasi dari catatan sistem sendiri (lihat [Cara kerja](#cara-kerja)). |
| 🪟 **Widget desktop** | Mati secara default. Nyalakan dari tray atau Pengaturan, tutup dengan tombol ×. Bisa digeser; posisinya diingat. |
| 🌗 **Tema** | Ikuti sistem, Terang, atau Gelap. |
| 🌍 **10 bahasa** | Mengikuti bahasa sistem, atau pilih di Pengaturan. |
| 🚀 **Autostart dan tray** | Jalan saat sistem menyala dan tetap di tray. |
| 🧹 **Bersih otomatis** | Data lebih dari 90 hari dihapus otomatis, jadi database tetap kecil. |

## Hemat memori

| Bagian | Peran | RAM (Windows, terukur) |
|---|---|---|
| `data-watch-daemon` | service ber-hak admin yang merekam pemakaian | **~4 MB** working set / ~3 MB private |
| `data-watch` (hanya tray / widget) | UI saat jendela utama ditutup | ~18 MB working set / ~5 MB private |
| `data-watch` (jendela terbuka) | dashboard | ~27 MB working set / ~11 MB private |

- Binary dibuild dengan `opt-level = "s"`, LTO, dan strip; executable UI sekitar 9 MB.
- UI memakai software renderer [Slint](https://slint.dev): tanpa Chromium/WebView dan tanpa konteks GPU.
- Jendela utama dihancurkan saat ditutup, jadi memorinya dikembalikan ke sistem.
- Impor riwayat OS sekali jalan dilakukan di **proses anak terpisah**, jadi memorinya langsung hilang setelah selesai.

## Instalasi

Unduh file untuk sistem Anda dari [**Releases**](../../releases/latest).

| OS | Langkah |
|---|---|
| **Windows 10/11** | Jalankan `DataWatch-x.y.z-windows-x64-setup.exe`. Hak admin dibutuhkan sekali, untuk memasang service perekam. |
| **Linux** | `tar xzf data-watch-*-linux-x64.tar.gz && cd data-watch-* && sudo ./install.sh` |
| **macOS** | Sama seperti Linux dengan arsip `macos`. Build belum di-notarize; installer menghapus flag karantina. |

Hapus instalasi di Linux/macOS dengan `sudo ./install.sh --uninstall`, atau di Windows lewat *Aplikasi & fitur*.

> [!TIP]
> Di Linux, pasang **vnStat** (`sudo apt install vnstat`) agar riwayat lama per interface ikut diimpor saat pertama berjalan.

## Cara kerja

Dua proses: **service** kecil ber-hak admin yang merekam, dan **UI** yang hanya membaca. Keduanya berkomunikasi lewat protokol JSON lokal di `127.0.0.1`.

| OS | Lalu lintas langsung per proses | Deteksi jaringan | Riwayat lama (diimpor sekali) |
|---|---|---|---|
| **Windows** | Event jaringan kernel ETW | WLAN API (SSID), jenis adapter | Catatan penggunaan data Windows (`GetAttributedNetworkUsageAsync`): ~60 hari, **per aplikasi dan per Wi-Fi/LAN** |
| **Linux** | Counter socket TCP `sock_diag` (UDP dihitung sebagai "lainnya") | NetworkManager / `iw`, jenis interface | Total harian **vnStat**, **per interface** (tanpa rincian per aplikasi) |
| **macOS** | `nettop` | `networksetup` / `ipconfig`, interface default | Tidak tersedia (macOS tidak menyimpan riwayat seperti ini) |

Impor bisa diulang manual kapan saja:

```sh
data-watch-daemon import-history --force    # Windows: terminal admin; Linux/macOS: sudo
```

### Keterbatasan

- **Linux:** aplikasi di depan (foreground) hanya terdeteksi di X11 (Wayland tidak punya API publik). Riwayat vnStat yang diimpor tampil sebagai *Semua aplikasi (vnStat)*.
- **macOS:** lalu lintas dihitung ke interface default saat itu; macOS terbaru bisa menyembunyikan SSID tanpa izin Lokasi.
- **Windows:** OS menyimpan sekitar 60 hari, dan impor butuh beberapa menit di latar belakang saat pertama berjalan.

## Privasi

Data Watch Desktop **tidak membuat koneksi internet**. Pemakaian disimpan di database SQLite lokal (`C:\ProgramData\DataWatch` di Windows, `/var/lib/data-watch` di Linux, `/Library/Application Support/DataWatch` di macOS), dan pengaturan di profil pengguna Anda.

## FAQ

<details>
<summary><b>Kenapa butuh admin / root?</b></summary>

Counter jaringan per proses (ETW di Windows, `sock_diag` di Linux, `nettop` di macOS) hanya tersedia untuk proses ber-hak tinggi. Hanya service kecil yang berjalan sebagai admin; UI berjalan sebagai Anda.
</details>

<details>
<summary><b>Angkanya sedikit beda dengan Pengaturan Windows.</b></summary>

Pengaturan Windows dan Data Watch menghitung di lapisan berbeda. Data Watch menghitung paket langsung per proses dan juga memisahkan depan dan latar belakang. Hari yang diimpor memakai angka Windows apa adanya.
</details>

<details>
<summary><b>Widget tidak muncul.</b></summary>

Widget mati secara default. Nyalakan dengan <i>Tampilkan widget</i> di menu tray atau di Pengaturan, dan tutup dengan tombol ×.
</details>

<details>
<summary><b>Hari-hari lama kosong setelah instalasi.</b></summary>

Impor riwayat OS berjalan sekali di latar belakang beberapa detik setelah service mulai dan butuh beberapa menit di Windows. Jika OS tidak mengembalikan apa pun (misalnya di macOS, atau Linux tanpa vnStat), hanya data langsung yang tampil. Jalankan <code>data-watch-daemon import-history --force</code> untuk mencoba lagi.
</details>

## Build dari source

```sh
cargo build --release -p data-watch -p data-watch-daemon
sudo target/release/data-watch-daemon install   # Windows: jalankan dari terminal admin
target/release/data-watch
cargo test --workspace
```

Linux butuh `libfontconfig1-dev libxkbcommon-dev libdbus-1-dev`.

| Crate | Fungsi |
|---|---|
| `crates/core` | model data dan penyimpanan SQLite |
| `crates/ipc` | protokol JSON lokal |
| `crates/collector` | pengumpul lalu lintas, jaringan, dan riwayat per OS |
| `crates/daemon` | service perekam |
| `app` | UI Slint, tray, dan widget |

## Lisensi

[MIT](LICENSE). UI dibuat dengan [Slint](https://slint.dev) di bawah lisensi royalty-free-nya.
