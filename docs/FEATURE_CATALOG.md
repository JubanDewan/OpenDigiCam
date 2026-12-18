# Katalog Fitur Pasca-Rebuild & Panduan Build — OpenDigiCam

Dokumen ini adalah katalog resmi seluruh fitur hasil pembangunan ulang *clean-room* **OpenDigiCam** (`Rust Core + UniFFI + Kotlin/Jetpack Compose`), catatan keunggulan & batasan teknis, serta panduan build hingga uji coba APK di perangkat Android.

---

## 1. Katalog Lengkap Semua Fitur Hasil Rebuild

### Fitur 1 — Kamera Foto Real-Time & Custom Resolusi
- **Fungsi:** Mengambil foto retro dengan live viewfinder yang identik dengan hasil akhir, mendukung preset resolusi klasik (`320×240` QVGA 0.08 MP, `640×480` VGA 0.3 MP, `800×600` SVGA, `1280×960` 1.3 MP, `1600×1200` 2.0 MP, `1280×720` HD) maupun input **custom `Width × Height` (`64..=4096 px`)**, aspek rasio (`4:3`, `1:1`, `16:9`), dan algoritma downscale (`Nearest`, `Bilinear`, `Lanczos`).
- **Cara Penggunaan di Aplikasi:**
  1. Buka layar utama **Kamera** → lihat pembacaan LCD di atas viewfinder (mis. `0.31 MP · 640x480 · 4:3`).
  2. Ketuk tombol **Efek & Res** di kanan bawah → pilih tab **Resolusi**.
  3. Pilih chip resolusi cepat atau masukkan angka bebas di **Lebar (W)** & **Tinggi (H)** lalu ketuk **Terapkan** (otomatis disimpan ke daftar resolusi kustom di SQLite).
  4. Pilih **Aspek Rasio** dan **Algoritma Downscale**, lalu ketuk tombol **Shutter** di tengah bawah untuk memotret.
- **Alur Kerja Internal di Rust:**
  - *Live Preview (sync fast-path):* `CameraController` mengambil frame `ImageAnalysis` (`RGBA_8888`), memangkas padding `rowStride` perangkat, lalu memanggil `OpenDigiCamCore::process_preview_frame` → `resolution::prepare_frame_resolution` (rotasi 0/90/180/270°, mirror kamera depan, crop aspek rasio menjaga orientasi potret/lanskap, downscale) → `PipelineExecutor::execute` → `Bitmap` dirender di viewfinder.
  - *Foto Final (async Tokio):* `ImageCapture` mengirim JPEG sensor → `OpenDigiCamCore::process_photo_bytes` di thread pool blocking Tokio → decode → `prepare_frame_resolution` → seluruh stage efek → encode JPEG sesuai `jpeg_quality` → disimpan ke `Pictures/OpenDigiCam` via `MediaStoreSaver`.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/resolution/mod.rs`, `rust-core/crates/features/src/lib.rs`, `rust-core/crates/ffi/src/lib.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/camera/CameraController.kt`, `.../ui/camera/CameraScreen.kt`, `.../ui/effects/EffectSheet.kt`

---

### Fitur 2 — Custom Setting Slider untuk Efek Retro (15 Parameter + Hook Ekstensi)
- **Fungsi:** Kontrol penuh dan gratis atas seluruh karakter warna, lensa optik jadul, sensor digital awal 2000-an, dan kompresi JPEG retro:
  - *Warna & Kontras:* Exposure (`-2.0..+2.0 EV`), Contrast (`0.2x..2.0x`), Saturation (`0%..200%`), Warmth (`-1.0..+1.0`), Tint (`-1.0..+1.0`).
  - *Optik Lensa Retro:* Softness / Unsharp Sharpen (`-1.0..+1.0`), Bloom / Halation (`0%..100%`), Chromatic Aberration (`0..8 px` radial shift R/B), Vignette (`0%..100%`).
  - *Sensor Retro & Kompresi:* ISO Grain (`0%..100%`), Ukuran Grain (`1.0x..4.0x`), Color Levels Kuantisasi (`OFF` atau `2..64` level), Bayer 4×4 Ordered Dither (`0%..100%`), CCD Vertical Smear (`0%..100%`), dan JPEG Quality (`10%..100%`).
- **Cara Penggunaan di Aplikasi:**
  1. Ketuk **Efek & Res** (dari layar Kamera maupun Editor Galeri) → pilih tab **Efek**.
  2. Geser slider mana pun untuk melihat perubahan secara real-time pada viewfinder atau preview foto galeri.
  3. Ketuk **Reset** untuk mengembalikan nilai ke preset aktif, atau **Simpan Preset** untuk menyimpannya sebagai preset kustom baru.
- **Alur Kerja Internal di Rust:**
  - `PipelineExecutor` mengeksekusi setiap `ImageEffectStage` aktif sesuai urutan deterministik:
    1. `order 100` — `ColorGradeStage`: gain eksposur $2^{\text{EV}}$, white balance warmth/tint, kontras berpusat di 0.5, saturasi Rec.709.
    2. `order 200` — `OpticalStage`: separable sliding-window box blur $O(W \times H)$ untuk softness/unsharp mask, ekstraksi highlight > 72% untuk bloom halation hangat, radial chromatic aberration, dan vignette radial.
    3. `order 300` — `SensorRetroStage`: deteksi kolom highlight > 240 untuk CCD vertical smear, grain ISO deterministik berbasis hash + `frame_index`, dan kuantisasi + matriks Bayer 4×4.
    4. `encode_jpeg`: menulis JPEG dengan `JpegEncoder::new_with_quality` untuk artefak blok DCT otentik pada kualitas rendah.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/effects/color_grade.rs`, `optical.rs`, `sensor_retro.rs`, `jpeg_codec.rs`, `rust-core/crates/domain/src/pipeline.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/ui/effects/EffectSheet.kt`

---

### Fitur 3 — Preset Kamera Jadul Bawaan & Manajemen Preset Kustom (SQLite + JSON)
- **Fungsi:** Menyediakan 6 preset kamera retro bawaan orisinal (`2001 VGA 0.3MP`, `2004 Flip Phone`, `CCD Cyber 1.3MP`, `ToyCam Warm 1:1`, `Pocket Mono Dither`, `Y2K Night Flash`) beserta kemampuan membuat, menduplikasi, menghapus preset kustom, serta ekspor/impor preset dalam format JSON portabel.
- **Cara Penggunaan di Aplikasi:**
  1. Di layar Kamera, geser **strip preset cepat** di atas tombol shutter untuk berpindah kamera dengan 1 ketukan.
  2. Ketuk **Semua Preset...** untuk membuka layar manajemen lengkap: duplikasi preset bawaan, hapus preset kustom, ketuk **JSON** untuk menyalin definisi preset, atau ketuk **Impor JSON** di kanan atas untuk memuat preset dari perangkat lain.
- **Alur Kerja Internal di Rust:**
  - Saat `OpenDigiCamCore::new(db_path)` dipanggil, `StorageService` menjalankan migrasi WAL SQLite lalu memanggil `PresetRepository::seed_builtins` (`INSERT OR IGNORE`).
  - Preset bawaan diproteksi dari penghapusan (`CoreError::ReadOnlyPreset`), dan jika preset bawaan dimodifikasi/disimpan, `PresetRepository::save` otomatis membuat salinan kustom baru dengan UUID.
  - `export_preset_json` & `import_preset_json` memvalidasi `PortablePresetEnvelope` (`schema_version = 1`) dan seluruh batas parameter sebelum disimpan.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/presets/mod.rs`, `rust-core/crates/storage/src/preset_repo.rs`, `rust-core/crates/domain/src/preset.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/ui/presets/PresetScreen.kt`, `.../viewmodel/OpenDigiCamViewModel.kt`

---

### Fitur 4 — Impor & Edit Foto dari Galeri
- **Fungsi:** Mengimpor foto apa pun dari galeri Android lalu menerapkan custom resolusi, seluruh 15 slider efek retro, preset, dan date stamp menggunakan engine Rust yang sama persis dengan kamera, lalu menyimpannya sebagai salinan baru tanpa mengubah foto asli.
- **Cara Penggunaan di Aplikasi:**
  1. Dari layar Kamera, ketuk tombol **Edit Foto**.
  2. Ketuk **Pilih Foto Galeri** (atau ikon galeri di kanan atas) dan pilih foto.
  3. Pilih preset dari strip bawah atau ketuk **Efek & Resolusi** untuk menyetel slider/resolusi/date stamp sambil melihat preview langsung.
  4. Ketuk **Simpan Salinan** untuk mengekspor ke `Pictures/OpenDigiCam/ODC_EDIT_*.jpg`.
- **Alur Kerja Internal di Rust:**
  - Android membaca byte gambar & orientasi EXIF (`ExifInterface`) lalu meneruskannya ke `OpenDigiCamCore::render_gallery_preview` (membatasi dimensi preview maks. 720 px agar respons slider cepat) dan `OpenDigiCamCore::export_gallery_photo` (resolusi target penuh + kompresi JPEG) secara asinkron di thread pool Tokio.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/gallery_editor/mod.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/ui/editor/GalleryEditorScreen.kt`, `.../camera/MediaStoreSaver.kt`

---

### Fitur 5 — Rekam Video Retro (Custom Resolusi, Efek & FPS Rendah)
- **Fungsi:** Merekam video `.mp4` bergaya camcorder/digicam lama dengan pilihan resolusi rendah (`320×240`, `480×480`, `640×480`, `800×600`, `1280×720`), target FPS retro (`8`, `12`, `15`, `24`, `30 fps`), bitrate terkontrol (`200–6000 kbps`), efek visual & date stamp real-time pada setiap frame, dan audio mikrofon AAC opsional.
- **Cara Penggunaan di Aplikasi:**
  1. Atur parameter video di **Efek & Res** → tab **Video**.
  2. Pada dek bawah Kamera, ubah sakelar dari **FOTO** ke **VIDEO RETRO**.
  3. Ketuk tombol merah **REC** untuk mulai merekam (indikator `REC 00:00 · XXFPS` muncul di pojok kiri atas viewfinder), lalu ketuk lagi untuk berhenti dan menyimpan ke `Movies/OpenDigiCam/ODC_VID_*.mp4`.
- **Alur Kerja Internal di Rust + Android:**
  - Rust `VideoSessionManager` mengatur FPS pacing (membuang frame kamera berlebih sesuai `target_fps`), mengunci dimensi genap wajib H.264 (`ensure_even_dimensions`), dan menjalankan efek retro dengan `frame_index` meningkat sehingga grain bergerak organik di setiap frame.
  - Android `RetroVideoRecorder` menggambar `Bitmap` hasil Rust ke `MediaCodec` (`video/avc` Surface input), menormalisasi PTS video mulai `0 µs` agar sinkron dengan encoder audio `AudioRecord` → `MediaCodec` (`audio/mp4a-latm`), lalu membungkusnya lewat `MediaMuxer` ke `.mp4`.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/video_retro/mod.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/camera/RetroVideoRecorder.kt`, `.../camera/CameraController.kt`

---

### Fitur 6 — Date/Time Stamp Retro Kustom
- **Fungsi:** Membubuhkan stempel tanggal/waktu bergaya LED kamera film/digicam (`'26 12 13`, `2026.12.13`, `13/12/2026 21:16`, `2026-12-13`, atau teks kustom hingga 32 karakter) di salah satu dari 4 sudut gambar, dengan 6 pilihan warna fosfor/LED dan slider ukuran.
- **Cara Penggunaan di Aplikasi:**
  1. Ketuk **Efek & Res** → tab **Stempel**.
  2. Aktifkan/matikan sakelar stempel, pilih format, sudut, warna LED, skala, atau ketik teks kustom.
- **Alur Kerja Internal di Rust:**
  - `DateStampStage` (`order 400`) merender glyph bitmap 5×7 orisinal (`domain/src/pixel_font.rs`) secara proporsional terhadap tinggi gambar dalam dua pass: pass 1 menggambar drop shadow gelap + halo fosfor lembut, pass 2 menggambar inti karakter terang agar kontras di latar terang maupun gelap.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/domain/src/pixel_font.rs`, `rust-core/crates/features/src/date_stamp/mod.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/ui/effects/EffectSheet.kt`

---

### Fitur 7 — Kontrol Kamera Lengkap, Riwayat Lokal & Extension Inspector
- **Fungsi:** Flash (`OFF`, `AUTO`, `ON`, `TORCH`), Timer (`0/3/5/10 detik` dengan hitung mundur layar penuh), Grid komposisi (`OFF`, `3×3`, `Golden Ratio`), Suara Shutter on/off, Flip Kamera depan/belakang, Pinch-to-Zoom & slider Zoom/EV, riwayat tangkapan di SQLite (`capture_history`), buka/bagikan hasil ke aplikasi lain, serta dialog inspeksi **Rust Core & Modul Terdaftar**.
- **Cara Penggunaan di Aplikasi:**
  - Gunakan baris HUD atas pada layar Kamera untuk Flash, Timer, Grid, Suara, dan Flip.
  - Gunakan pinch pada viewfinder atau slider `ZOOM` & `EV` di bawah viewfinder.
  - Ketuk **Hasil (N)** di kiri bawah untuk membuka layar **Riwayat Tangkapan**; ketuk ikon **Info (i)** di kanan atas untuk memeriksa versi Rust Core, versi SQLite, status izin offline, dan daftar seluruh modul fitur/ekstensi aktif.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/storage/src/settings_repo.rs`, `history_repo.rs`, `rust-core/crates/domain/src/extension.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/ui/camera/CameraScreen.kt`, `.../ui/gallery/HistoryScreen.kt`, `.../ui/navigation/NavGraph.kt`

---

### Fitur 8 (Ekstensi Tahap 6) — Filter Halftone & CRT Scanline (Toggleable)
- **Fungsi:** Dua filter retro modular tambahan yang dapat diaktifkan dan dinonaktifkan secara independen tanpa mengubah fitur lain:
  - **Filter Halftone:** Efek titik cetak/koran retro (*dot screen*) dengan kontrol **Ukuran Dot (`3..=14 px`)** dan **Kekuatan Halftone (`0%..100%`)**, mempertahankan nuansa warna subjek.
  - **CRT Scanline:** Efek monitor/TV tabung klasik dengan kontrol **Intensitas Scanline (`0%..100%`)**, **Jarak Garis / Pitch (`2..=6 px`)**, **RGB Phosphor Mask (`0%..100%`)**, dan **Kelengkungan Tabung CRT (`0%..100%`)** lengkap dengan bezel kaca gelap di tepi.
- **Cara Penggunaan di Aplikasi:**
  1. Buka **Efek & Res** (dari Kamera atau Editor Galeri) → pilih tab **Ekstensi**.
  2. Aktifkan/nonaktifkan sakelar **Filter Halftone** dan/atau **CRT Scanline** secara terpisah.
  3. Atur slider intensitas, ukuran dot, pitch, phosphor mask, atau kelengkungan; indikator `[HT]` / `[CRT]` otomatis tampil pada LCD viewfinder.
  4. Konfigurasi dapat disimpan ke dalam Preset Kustom maupun diekspor ke JSON (otomatis tersimpan di `extra_params_json`).
- **Alur Kerja Internal di Rust:**
  - Didaftarkan melalui *Extension Point* (`FeatureModule` + `ImageEffectStage`, `order = 340` — setelah `SensorRetroStage` dan sebelum `DateStampStage` agar teks stempel tetap tajam di atas scanline/halftone), diisolasi di bawah Cargo feature flag `ext_halftone_crt`.
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/ext_halftone_crt/mod.rs`
  - Android: `android-app/app/src/main/java/com/opendigicam/app/core/UiModels.kt` (`UiHalftoneCrtParams`), `.../ui/effects/EffectSheet.kt` (`ExtensionsTab`), `.../ui/camera/CameraScreen.kt`

---

### Fitur 9 (Ekstensi Tahap 6) — Impor 3D LUT `.cube` (Toggleable + Persisten)
- **Fungsi:** Memuat file **3D LUT standar Adobe `.cube`** (`LUT_3D_SIZE` `2..=65`, mendukung `TITLE`, `DOMAIN_MIN`, `DOMAIN_MAX`) dari penyimpanan perangkat untuk pewarnaan film/sinematik kustom, dapat diaktifkan/dinonaktifkan instan tanpa menghapus file, dilengkapi slider **Kekuatan LUT (`0%..100%`)**, dan tersimpan persisten di SQLite (`extension_state`) sehingga otomatis pulih saat aplikasi dibuka kembali.
- **Cara Penggunaan di Aplikasi:**
  1. Buka **Efek & Res** → tab **Ekstensi** → kartu **3D LUT (`.cube`)**.
  2. Ketuk **Impor File `.cube`** dan pilih file `.cube` dari penyimpanan Android.
  3. Gunakan sakelar ON/OFF untuk membandingkan sebelum/sesudah secara instan, geser **Kekuatan 3D LUT**, atau ketuk **Hapus** untuk melepas LUT. Indikator `[LUT]` muncul pada LCD viewfinder saat aktif.
- **Alur Kerja Internal di Rust:**
  - `ParsedLut3D::parse_cube` memvalidasi header & tabel `N^3` RGB float murni di Rust (menolak 1D LUT atau data korup dengan error jelas).
  - `Lut3DStage` (`order = 150`, setelah `ColorGradeStage` dan sebelum efek optik/grain) melakukan **interpolasi trilinear 3D** real-time dari `Arc<Lut3DStore>` tanpa alokasi per-piksel, dan menyimpan payload `.cube` + status aktif ke SQLite tabel `extension_state` (`module_id = "ext_lut3d"`).
- **Lokasi File Kode:**
  - Rust: `rust-core/crates/features/src/ext_lut3d/mod.rs`, `rust-core/crates/ffi/src/lib.rs` (`import_lut_cube`, `set_lut_enabled`, `set_lut_strength`, `clear_lut`, `get_lut_status`)
  - Android: `android-app/app/src/main/java/com/opendigicam/app/camera/MediaStoreSaver.kt` (`loadCubeLutText`), `.../core/CoreBridge.kt`, `.../viewmodel/OpenDigiCamViewModel.kt`, `.../ui/effects/EffectSheet.kt`

---

## 2. Perbedaan Teknis & Keunggulan Versi Rebuild

| Aspek | Keunggulan & Detail Teknis OpenDigiCam |
| :--- | :--- |
| **Privasi & Nol Pelacak** | `AndroidManifest.xml` **tidak meminta izin `android.permission.INTERNET`** sama sekali. Tidak ada SDK iklan, Firebase Analytics/Crashlytics, maupun pemanggilan server lisensi/paywall. |
| **Konsistensi Visual (WYSIWYG)** | Live viewfinder, hasil foto, edit galeri, dan video retro seluruhnya melewati **satu pipeline piksel Rust yang sama**, bukan shader preview terpisah yang sering berbeda dengan hasil akhir. |
| **Performa Native Tanpa GC Pause** | Seluruh pengolahan piksel (separable box blur $O(W \times H)$, Bayer dither, chromatic aberration, grain deterministik, JPEG encoder) dijalankan di kode native Rust (`opt-level = 3`, LTO `thin`), menghindari alokasi objek JVM besar di setiap frame. |
| **Ukuran APK Ramping & Legal** | Tidak memaketkan FFmpeg GPL (~40 MB+) dan tidak menyertakan font/aset berhak cipta; video memanfaatkan hardware `MediaCodec` + `MediaMuxer` bawaan Android, dan font stempel ditulis 100% orisinal di Rust. |
| **Ekstensibilitas (Tahap 6)** | Fitur baru cukup mengimplementasikan `ImageEffectStage` / `FeatureModule`, mendaftarkan 1 baris di `build_default_registry()`, dan otomatis muncul di UI slider lewat `list_registered_modules()` + penyimpanan `extra_params_json` & `extension_state`. |
| **Batasan Teknis yang Perlu Diketahui** | 1) Preview real-time berjalan di CPU Rust (sangat mulus untuk 320×240 hingga 640×480; bila pengguna menyetel custom resolusi sangat tinggi seperti 4000×3000 pada perangkat lama, frame rate live viewfinder dapat turun sementara hasil tangkapan foto tetap penuh). 2) Pada perangkat Android tanpa izin `RECORD_AUDIO`, video tetap direkam secara otomatis tanpa audio. 3) Signing build `release` saat ini memakai debug keystore bawaan sampai Anda menambahkan `signingConfigs.release` dengan keystore pribadi. |

---

## 3. Panduan Build & Uji Coba APK

### Langkah 1 — Pastikan Prasyarat Toolchain Terpasang (Windows PowerShell)
```powershell
# 1. Pasang Rustup + Rust Stable (lewati jika sudah terpasang)
winget install -e --id Rustlang.Rustup

# Buka terminal baru agar ~/.cargo/bin masuk PATH, lalu pasang target Android & cargo-ndk:
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-ndk

# 2. Pasang Android NDK r27c melalui sdkmanager di Android SDK Anda:
& "$env:ANDROID_HOME\cmdline-tools\latest\bin\sdkmanager.bat" "ndk;27.2.12479018"

# 3. Verifikasi seluruh prasyarat environment:
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -CheckEnv
```

### Langkah 2 — Jalankan Unit & Integration Test Rust Core
```powershell
cargo test --manifest-path .\rust-core\Cargo.toml --workspace
```
Pastikan seluruh **15 pengujian** (`opendigicam-domain`: 4, `opendigicam-features`: 8, `opendigicam-storage`: 2, `opendigicam-ffi`: 1 end-to-end) berstatus `ok`.

### Langkah 3 — Kompilasi Rust (`.so`) + Generate UniFFI Kotlin + Build APK
```powershell
# Build APK Debug (arm64-v8a & armeabi-v7a):
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -Mode debug

# Build APK Release (R8 minify + shrinkResources + Rust opt-level=3):
powershell -ExecutionPolicy Bypass -File .\scripts\build_apk.ps1 -Mode release
```
Output APK berada di:
- Debug: `android-app\app\build\outputs\apk\debug\app-debug.apk`
- Release: `android-app\app\build\outputs\apk\release\app-release.apk`

### Langkah 4 — Instalasi ke HP Android via `adb`
1. Aktifkan **USB Debugging** di *Developer Options* pada ponsel Android dan sambungkan kabel USB.
2. Periksa koneksi perangkat:
   ```powershell
   adb devices
   ```
3. Pasang APK langsung (atau tambahkan flag `-Install` pada `build_apk.ps1`):
   ```powershell
   adb install -r .\android-app\app\build\outputs\apk\debug\app-debug.apk
   ```

---

## 4. Checklist Pengujian Manual Setiap Fitur di Perangkat Android

| No | Skenario Uji | Ekspektasi Hasil |
| :-: | :--- | :--- |
| 1 | **Izin & Privasi** | Aplikasi hanya meminta izin Kamera (dan Mikrofon saat merekam). Di *App Info → Permissions*, tidak ada izin akses jaringan/internet. |
| 2 | **Live Viewfinder & Orientasi** | Viewfinder tampil tegak (tidak miring/terpotong aneh) baik kamera belakang maupun depan (tercermin wajar di kamera depan). |
| 3 | **Custom Resolusi Kamera** | Ubah resolusi ke `320×240` (Nearest), potret foto, lalu cek detail file di Galeri → dimensi tepat `240×320` (potret) atau `320×240` (lanskap). Coba input angka kustom (mis. `512×384`) → berhasil tersimpan dan muncul di chip resolusi cepat. |
| 4 | **Slider Efek Retro** | Geser `Saturation` ke `0%` → viewfinder langsung hitam-putih; naikkan `Color Levels` ke `4` + `Bayer Dither` ke `80%` → pola dither muncul langsung; turunkan `JPEG Quality` ke `20%` → ukuran file hasil foto jauh lebih kecil dengan artefak blok khas. |
| 5 | **Preset Bawaan & Kustom + JSON** | Coba semua 6 preset bawaan; ubah slider lalu tekan **Simpan Preset** → muncul di strip & tetap ada setelah aplikasi ditutup-buka; ekspor JSON lalu impor kembali → preset kustom baru terbentuk. |
| 6 | **Date/Time Stamp** | Aktifkan stempel, ubah sudut (`TopLeft`/`BottomRight`), ganti warna LED, isi teks kustom → terlihat jelas pada preview & hasil foto final. |
| 7 | **Impor & Edit Foto Galeri** | Buka **Edit Foto**, pilih foto potret dari galeri → tampil tegak sesuai EXIF, ubah efek, tekan **Simpan Salinan** → file `ODC_EDIT_*.jpg` baru muncul di `Pictures/OpenDigiCam` sementara foto asli tidak berubah. |
| 8 | **Rekam Video Retro** | Pindah ke mode **VIDEO RETRO**, set `320×240` @ `12 FPS`, rekam 5–10 detik sambil berbicara → file `ODC_VID_*.mp4` tersimpan di `Movies/OpenDigiCam`, dapat diputar mulus dengan audio sinkron dan efek retro permanen di dalam video. |
| 9 | **Kontrol Kamera & Riwayat** | Uji Flash/Torch, Timer 3 detik, Grid 3×3/Golden, Pinch Zoom, EV slider, dan layar **Hasil** (buka foto/video, bagikan, serta cek dialog **Info Rust Core & Modul**). |
| 10 | **Halftone & CRT Scanline** | Buka tab **Ekstensi**, aktifkan **Halftone** (cek pola dot & ukuran dot) dan **CRT Scanline** (cek garis pindai, phosphor RGB, dan kelengkungan kaca), lalu nonaktifkan masing-masing dan pastikan gambar kembali normal. |
| 11 | **Impor 3D LUT `.cube`** | Di tab **Ekstensi**, ketuk **Impor File `.cube`**, pilih file `.cube` 3D → warna viewfinder langsung berubah dan indikator `[LUT]` tampil; uji sakelar OFF/ON, slider kekuatan, lalu tutup dan buka ulang aplikasi untuk memastikan LUT tetap tersimpan. |
