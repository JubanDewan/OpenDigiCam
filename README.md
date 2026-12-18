![Banner OpenDigiCam: aplikasi kamera digital retro untuk Android berbasis Rust Core](docs/assets/banner.jpg)

# OpenDigiCam

Aplikasi kamera digital retro dan lo-fi untuk Android yang dibangun secara *clean-room* menggunakan Rust Core, UniFFI, dan Kotlin (Jetpack Compose). OpenDigiCam berjalan sepenuhnya offline tanpa izin `INTERNET`, tanpa iklan, tanpa paywall, dan tanpa pelacak.

Semua tampilan live viewfinder, tangkapan foto, editor galeri, dan perekaman video diproses melalui satu pipeline piksel Rust yang sama sehingga tampilan di layar sesuai dengan hasil file yang tersimpan.

| Komponen | Spesifikasi |
| :--- | :--- |
| Aplikasi Android | Kotlin 2.1.10, Jetpack Compose (Material 3), CameraX 1.4.1, `MediaCodec` + `MediaMuxer` |
| Engine Native | Rust Edition 2021 (MSRV 1.82), UniFFI 0.28.3, Tokio, `rusqlite` (SQLite bundled) |
| Target Android | `minSdk 26` (Android 8.0+), `targetSdk 35`, `compileSdk 36` |
| ABI Didukung | `arm64-v8a`, `armeabi-v7a` (opsi `x86_64` tersedia lewat argumen skrip build) |
| Lisensi | `MIT OR Apache-2.0` (mengacu pada `rust-core/Cargo.toml`) |

---

## Fitur

### Kamera foto dan resolusi kustom
- Preset resolusi klasik siap pakai: `320x240` (QVGA 0.08 MP), `640x480` (VGA 0.3 MP), `800x600` (SVGA 0.5 MP), `1280x960` (1.3 MP), `1600x1200` (2.0 MP), dan `1280x720` (HD).
- Input resolusi kustom bebas dari `64` hingga `4096 px` pada sisi lebar maupun tinggi, tersimpan lokal di SQLite.
- Pilihan aspek rasio (`4:3`, `1:1`, `16:9`) dengan orientasi potret/lanskap tetap terjaga, serta tiga filter downscale (`Nearest`, `Bilinear`, `Lanczos`).
- Kontrol kamera langsung di HUD: flash (`OFF`, `AUTO`, `ON`, `TORCH`), timer (`0`, `3`, `5`, `10` detik), grid komposisi (`OFF`, `3x3`, `Golden Ratio`), suara shutter, kamera depan/belakang, pinch-to-zoom, serta slider Zoom dan EV.

![Perbandingan resolusi kustom dan filter downscale Nearest, Bilinear, dan Lanczos dengan pembesaran 4x](docs/assets/resolution_downscale.jpg)

### 15 slider efek retro di Rust
Seluruh pengolahan warna, optik, dan sensor dapat diatur secara real-time di viewfinder maupun editor galeri:

| Tahap | Parameter dan rentang |
| :--- | :--- |
| Warna dan kontras (`ColorGradeStage`) | Exposure (`-2.0..+2.0 EV`), Contrast (`0.2..2.0x`), Saturation (`0..200%`), Warmth (`-1.0..+1.0`), Tint (`-1.0..+1.0`) |
| Optik lensa (`OpticalStage`) | Softness/Sharpen (`-1.0..+1.0`), Bloom/Halation (`0..100%`), Chromatic Aberration (`0..8 px`), Vignette (`0..100%`) |
| Sensor dan kompresi (`SensorRetroStage` + JPEG) | ISO Grain (`0..100%`), Grain Size (`1.0..4.0x`), Color Quantization (`OFF` atau `2..64` level), Bayer 4x4 Ordered Dither (`0..100%`), CCD Vertical Smear (`0..100%`), JPEG Quality (`10..100%`) |

![Demonstrasi efek individual Rust Core: Warmth dan Bloom, Chromatic Aberration, CCD Smear, Bayer 4x4 Dither, ISO Grain, kompresi JPEG Q12, dan 3D LUT](docs/assets/effects_breakdown.jpg)

### Editor foto galeri
Pengguna dapat mengimpor foto dari galeri Android (termasuk koreksi orientasi EXIF), mengeditnya memakai resolusi, preset, slider efek, ekstensi, dan stempel tanggal yang sama dengan kamera, lalu menyimpannya sebagai salinan baru di `Pictures/OpenDigiCam/ODC_EDIT_*.jpg` tanpa menimpa foto asli.

### Rekam video retro
Merekam video `.mp4` dengan resolusi rendah (dimensi genap `128..=1920 px`, preset `320x240` sampai `1280x720`), target frame rate retro (`8`, `12`, `15`, `24`, `30 fps`), bitrate terkontrol, efek dan stempel tanggal per-frame di Rust, serta audio mikrofon AAC opsional. Encoding menggunakan hardware `MediaCodec` (H.264/AAC) dan `MediaMuxer` bawaan Android tanpa memaketkan FFmpeg. Hasil video disimpan di `Movies/OpenDigiCam/ODC_VID_*.mp4`.

### Date/time stamp orisinal
Renderer font bitmap 5x7 ditulis langsung di Rust (`pixel_font.rs`) tanpa aset font pihak ketiga. Mendukung 4 format tanggal (`'26 12 13`, `2026.12.13`, `13/12/2026 21:16`, `2026-12-13`), teks kustom hingga 32 karakter, 4 sudut penempatan, 6 pilihan warna LED/fosfor, dan slider skala (`0.5..2.5`).

![Galeri stempel tanggal dan teks kustom font bitmap 5x7 pada 4 sudut dengan warna LED berbeda](docs/assets/datestamp_gallery.jpg)

### Ekstensi filter modular

#### Halftone dan CRT Scanline (`ext_halftone_crt`)
Dua filter tambahan dengan sakelar ON/OFF terpisah. Filter Halftone menghasilkan pola titik cetak (dot-screen) dengan kontrol ukuran dot (`3..14 px`) dan kekuatan efek. Filter CRT Scanline menyimulasikan layar tabung dengan pengaturan intensitas garis pindai, pitch (`2..6 px`), RGB phosphor mask, dan kelengkungan kaca tabung. Konfigurasi keduanya ikut tersimpan ke preset kustom dan ekspor JSON.

#### Impor 3D LUT `.cube` (`ext_lut3d`)
Parser dan interpolator trilinear 3D LUT standar Adobe `.cube` (`LUT_3D_SIZE` `2..=65`, mendukung `TITLE`, `DOMAIN_MIN`, dan `DOMAIN_MAX`) yang berjalan murni di Rust. Pengguna dapat mengimpor file `.cube` dari penyimpanan lokal, menyalakan atau mematikan LUT secara instan, mengatur slider kekuatan, dan menyimpannya secara persisten di SQLite.

![Perbandingan ekstensi modular OpenDigiCam: Halftone dot-screen, CRT scanline dan mask, 3D LUT .cube, serta gabungan seluruhnya](docs/assets/extensions_showcase.jpg)

### Riwayat lokal dan inspeksi core
Foto dan video yang dihasilkan tercatat di SQLite (`capture_history`) agar dapat dibuka atau dibagikan ulang dari layar Riwayat. Dialog informasi di layar Kamera menampilkan versi Rust Core, versi SQLite, status offline, dan daftar modul fitur yang aktif.

---

## Preset Bawaan

![Perbandingan hasil 6 preset bawaan OpenDigiCam dan ekstensi Halftone/CRT yang dirender langsung oleh Rust Core](docs/assets/preset_showcase.jpg)

![Perbandingan preset OpenDigiCam pada skenario malam: bloom, halation, dan CCD vertical smear](docs/assets/night_showcase.jpg)

*Seluruh sampel di atas diproses langsung oleh `PipelineExecutor` Rust Core `OpenDigiCam` (termasuk kompresi JPEG sesuai preset dan font stempel 5x7 bawaan).*

OpenDigiCam menyertakan 6 preset kamera bawaan yang diproteksi dari penghapusan. Mengubah dan menyimpan preset bawaan otomatis membuat salinan preset kustom baru di SQLite. Preset kustom dapat diduplikasi, dihapus, diekspor, dan diimpor menggunakan format JSON portabel (`schema_version = 1`).

| Preset | Resolusi & Rasio | Downscale | Karakter Utama | Video Default |
| :--- | :--- | :--- | :--- | :--- |
| `2001 VGA 0.3MP` | `640x480` (`4:3`) | Bilinear | Warna hangat, grain halus, JPEG quality 58, stempel oranye | `640x480` @ 15 fps |
| `2004 Flip Phone` | `320x240` (`4:3`) | Nearest | Piksel tegas, noise kuat, kuantisasi 16-level + Bayer dither, JPEG 35 | `320x240` @ 12 fps |
| `CCD Cyber 1.3MP` | `1280x960` (`4:3`) | Bilinear | Tajam, rona sejuk cyan-magenta, bloom cerah, CCD vertical smear | `640x480` @ 24 fps |
| `ToyCam Warm 1:1` | `640x640` (`1:1`) | Bilinear | Format persegi, lensa lembut, vignette dalam, rona keemasan | `480x480` @ 15 fps |
| `Pocket Mono Dither` | `320x240` (`4:3`) | Nearest | Monokrom 4-level Bayer dither, kontras tinggi, stempel hijau fosfor | `320x240` @ 10 fps |
| `Y2K Night Flash` | `800x600` (`4:3`) | Bilinear | Kontras tegas, ISO grain kasar, halation kuat, stempel merah LED | `640x480` @ 15 fps |

---

## Arsitektur dan Pipeline

Lapisan UI Android (Jetpack Compose + CameraX) hanya menangani kamera, penyimpanan `MediaStore`, dan encoding `MediaCodec`. Seluruh logika pemrosesan gambar, manajemen preset, validasi parameter, dan penyimpanan SQLite berada di workspace Rust dan diekspos ke Kotlin melalui UniFFI (`libopendigicam_core.so`).

![Diagram arsitektur OpenDigiCam: Android Jetpack Compose, UniFFI, pipeline Rust Core, dan SQLite WAL](docs/assets/architecture.svg)

Setiap frame melewati urutan tahap deterministik berikut di `PipelineExecutor`:

```text
Input Frame (CameraX RGBA / JPEG Galeri)
  -> Orientasi, mirror kamera depan, crop aspek rasio, dan downscale
  -> [100] effect_color_grade   (exposure, warmth/tint, contrast, saturation)
  -> [150] ext_lut3d            (interpolasi trilinear 3D LUT .cube)
  -> [200] effect_optical       (softness/sharpen, bloom, chromatic aberration, vignette)
  -> [300] effect_sensor_retro  (CCD smear, ISO grain, color quantization + Bayer 4x4)
  -> [340] ext_halftone_crt     (dot-screen halftone dan CRT scanline)
  -> [400] date_stamp           (bitmap pixel font 5x7)
  -> Output (Viewfinder Bitmap / JPEG Encoder / MediaCodec H.264 Surface)
```

---

## Struktur Repositori

```text
OpenDigiCam/
├── android-app/                  # Aplikasi Android (Kotlin, Jetpack Compose, CameraX, Gradle)
│   └── app/src/main/java/com/opendigicam/app/
│       ├── camera/               # CameraController, MediaStoreSaver, RetroVideoRecorder
│       ├── core/                 # CoreBridge (wrapper UniFFI) dan UiModels
│       ├── ui/                   # Layar Kamera, EffectSheet, Editor Galeri, Preset, Riwayat
│       └── viewmodel/            # OpenDigiCamViewModel
├── rust-core/                    # Workspace Rust
│   └── crates/
│       ├── domain/               # Model data, validasi, trait pipeline/ekstensi, pixel font 5x7
│       ├── features/             # 10 modul fitur dengan Cargo feature flags
│       ├── storage/              # SQLite WAL, migrasi skema, repositori preset/settings/riwayat
│       ├── ffi/                  # Antarmuka UniFFI (sync fast-path + async Tokio + panic guard)
│       └── uniffi-bindgen/       # Generator binding Kotlin dari library .so
├── scripts/
│   ├── build_apk.ps1             # Skrip build otomatis untuk Windows PowerShell
│   └── build_apk.sh              # Skrip build otomatis untuk Linux/macOS
└── docs/
    ├── assets/
    │   ├── architecture.svg          # Diagram arsitektur dan pipeline Rust Core
    │   ├── banner.jpg                # Banner header repositori
    │   ├── datestamp_gallery.jpg     # Sampel 4 format dan sudut stempel bitmap 5x7
    │   ├── effects_breakdown.jpg     # Demonstrasi efek Rust individual dan 3D LUT
    │   ├── extensions_showcase.jpg   # Sampel ekstensi Halftone, CRT Scanline, dan 3D LUT
    │   ├── night_showcase.jpg        # Perbandingan preset pada skenario malam
    │   ├── preset_showcase.jpg       # Perbandingan 6 preset bawaan pada skenario siang
    │   └── resolution_downscale.jpg  # Perbandingan Nearest, Bilinear, dan Lanczos (zoom 4x)
    └── FEATURE_CATALOG.md            # Katalog fitur rinci dan checklist uji manual
```

---

## Izin dan Privasi

OpenDigiCam tidak mendeklarasikan izin `android.permission.INTERNET` di `AndroidManifest.xml`. Seluruh database preset, pengaturan, riwayat, dan file LUT disimpan lokal di perangkat.

| Izin Android | Tujuan Penggunaan |
| :--- | :--- |
| `CAMERA` | Live viewfinder, pengambilan foto, dan perekaman video |
| `RECORD_AUDIO` | Rekaman suara mikrofon opsional saat merekam video retro |
| `READ_MEDIA_IMAGES` / `READ_MEDIA_VIDEO` | Membuka foto dari galeri di Android 13+ |
| `READ_EXTERNAL_STORAGE` (maks. API 32) | Membuka foto dari galeri di Android 8.0 sampai 12 |
| `WRITE_EXTERNAL_STORAGE` (maks. API 28) | Menyimpan hasil ke `MediaStore` pada Android 8.0 dan 9.0 |

---

## Prasyarat Build

Pastikan komponen berikut terpasang sebelum membangun APK dari kode sumber:

- JDK 17 atau JDK 21 (`JAVA_HOME`)
- Android SDK (`ANDROID_HOME` atau `ANDROID_SDK_ROOT`) dengan platform API 36
- Android NDK r27 atau lebih baru (contoh: `sdkmanager "ndk;27.2.12479018"`)
- Rust stable 1.82+ (`rustup` dan `cargo`)
- Target Rust Android sesuai ABI:
  ```bash
  rustup target add aarch64-linux-android armv7-linux-androideabi
  ```
- `cargo-ndk`:
  ```bash
  cargo install cargo-ndk
  ```

---

## Cara Build APK

```bash
git clone https://github.com/JubanDewan/OpenDigiCam.git
cd OpenDigiCam
```

### Windows (PowerShell)

```powershell
# 1. Periksa semua prasyarat environment
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -CheckEnv

# 2. Build APK Debug (arm64-v8a dan armeabi-v7a)
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -Mode debug

# 3. Build APK Debug dan pasang langsung ke perangkat via adb
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -Mode debug -Install

# 4. Build APK Release (R8 minify, shrinkResources, Rust opt-level=3)
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -Mode release
```

Opsi tambahan pada `build_apk.ps1`: `-Abis arm64-v8a` untuk memilih ABI tertentu (termasuk `x86_64` untuk emulator), dan `-SkipRust` bila library `.so` serta binding Kotlin tidak berubah.

### Linux / macOS (Bash)

```bash
chmod +x ./scripts/build_apk.sh

# 1. Periksa prasyarat environment
./scripts/build_apk.sh --check-env

# 2. Build APK Debug
./scripts/build_apk.sh --mode debug

# 3. Build APK Release dan pasang via adb
./scripts/build_apk.sh --mode release --install
```

Opsi tambahan pada `build_apk.sh`: `--abis arm64-v8a,armeabi-v7a` dan `--skip-rust`.

### Lokasi output APK

- Debug: `android-app/app/build/outputs/apk/debug/app-debug.apk`
- Release: `android-app/app/build/outputs/apk/release/app-release.apk`

---

## Pengujian

Jalankan seluruh pengujian unit dan integrasi Rust Core dengan perintah:

```bash
cargo test --manifest-path ./rust-core/Cargo.toml --workspace
```

Workspace ini memiliki 15 pengujian yang mencakup seluruh crate inti:
- `opendigicam-domain` (4 tes): validasi buffer `RgbaFrame`, validasi parameter & warna hex, pengurutan stage di `FeatureRegistry`, dan pengukuran/render `pixel_font`.
- `opendigicam-features` (8 tes): urutan modul default, crop & orientasi resolusi, determinisme efek & stempel tanggal, kompresi JPEG & editor galeri, validasi 6 preset bawaan + JSON roundtrip, FPS pacing sesi video, toggle independen Halftone/CRT, serta parsing & interpolasi 3D LUT `.cube`.
- `opendigicam-storage` (2 tes): seeding & proteksi preset bawaan, CRUD preset kustom, pengaturan, riwayat, dan `extension_state`.
- `opendigicam-ffi` (1 tes): alur end-to-end `OpenDigiCamCore`.

Untuk pengujian manual langsung di perangkat Android (11 skenario uji), lihat bagian checklist di [`docs/FEATURE_CATALOG.md`](docs/FEATURE_CATALOG.md).

---

## Menambah Modul Ekstensi

Arsitektur Rust Core memisahkan fitur melalui trait `FeatureModule` dan `ImageEffectStage` (`rust-core/crates/domain/src/extension.rs`):

1. Buat modul baru di `rust-core/crates/features/src/` dan tambahkan Cargo feature flag di `rust-core/crates/features/Cargo.toml`.
2. Implementasikan `FeatureModule` (dan `ImageEffectStage` jika modul memproses frame piksel) dengan nilai `order()` sesuai posisi di pipeline.
3. Daftarkan modul di `build_registry_with_lut()` pada `rust-core/crates/features/src/lib.rs`.
4. Simpan parameter per-preset di `EffectParams.extra_params` (`extra_params_json`) atau state persisten lintas preset di tabel SQLite `extension_state`.

---

## Batasan Teknis

- Live viewfinder diproses di CPU lewat Rust. Pada resolusi retro (`320x240` hingga `640x480`) frame rate berjalan mulus, tetapi memilih resolusi kustom sangat tinggi (misalnya `4000x3000`) di perangkat lama dapat menurunkan frame rate viewfinder meskipun foto tetap disimpan pada resolusi penuh.
- Jika izin `RECORD_AUDIO` ditolak, perekaman video tetap berjalan secara otomatis tanpa trek audio.
- Konfigurasi `buildTypes.release` di `android-app/app/build.gradle.kts` saat ini masih memakai `signingConfigs.debug`. Tambahkan `signingConfigs.release` dengan keystore pribadi sebelum mendistribusikan APK rilis ke publik.

---

## Dokumentasi Lanjutan

Rincian alur kerja internal tiap fitur, lokasi file kode Rust dan Kotlin, serta checklist pengujian manual tersedia di [`docs/FEATURE_CATALOG.md`](docs/FEATURE_CATALOG.md).

---

## Lisensi

OpenDigiCam menggunakan lisensi ganda `MIT OR Apache-2.0`, sebagaimana dideklarasikan pada `rust-core/Cargo.toml`.
