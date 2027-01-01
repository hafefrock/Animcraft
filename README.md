# Animcraft

Studio animasi **2D-first** untuk Android, dengan mesin inti Rust dan kerangka aplikasi Android Kotlin/Jetpack Compose.

## Arsitektur

- Mesin inti: Rust (`crates/animcraft-core`).
- Renderer dan kontrak GPU: Rust (`crates/animcraft-renderer`).
- Batas library native Android: Rust `cdylib` (`crates/animcraft-android` → `libanimcraft_android.so`).
- Aplikasi Android dan integrasi platform: Kotlin + Jetpack Compose (`app/`, namespace `com.animcraft.app`).
- Target ABI native: `arm64-v8a` (`aarch64-linux-android`) dan `armeabi-v7a` (`armv7-linux-androideabi`).
- Fokus utama: produksi animasi 2D; 3D digunakan sebagai latar, objek, kamera, dan lingkungan pendukung.
- SVG direncanakan sebagai aset yang dapat diedit dan dianimasikan melalui timeline Animcraft, bukan hanya dirasterisasi.
- JavaScript direncanakan sebagai bahasa scripting/plugin untuk automation, animation scripting, tool, efek, dan ekstensi melalui API host yang terversi.

## Status Saat Ini

**Tahap 0 dan Tahap 1 selesai berdasarkan build, integrasi, serta pengujian perangkat yang dilaporkan. Tahap 2 sedang berjalan.** Renderer GLES2 native sudah terhubung ke Kotlin dan diuji pada perangkat untuk clear frame, rectangle, indexed batch, RGBA8 texture, rotasi, pause/resume, navigasi tab, dan Surface/Presenter recreation. Pemulihan EGL context loss secara alami belum dipaksa dan diverifikasi secara terpisah. Tahap 2 telah memulai model raster RGBA8, layer stack, brush stroke, dan undo/redo di `animcraft-core`; lihat `docs/stage-2-raster-layers.md`.

Target arsitektur rendering ditetapkan: Skia sebagai graphics engine 2D native; FFmpeg untuk media audio/video dan ekspor; HTML5 Canvas 2D-compatible API sebagai antarmuka drawing ekstensi JavaScript; Rust sebagai core; Kotlin sebagai UI Android. GLES2 tetap menjadi backend aktif sampai prototype Skia lolos pengujian ARM64/ARM32, lifecycle, performa, dan packaging. Belum ada dependency Skia/FFmpeg/JavaScript runtime yang ditambahkan; integrasi dilakukan bertahap setelah gerbang teknis terpenuhi. Lihat [dokumen arsitektur rendering/SVG/media](docs/technology-evaluation-rendering-svg-media.md) dan [arsitektur JavaScript](docs/javascript-runtime-extension-architecture.md).

## Panduan AI dan Kontributor

Panduan engineering untuk Claude dan AI coding lain tersedia di [`CLAUDE.md`](CLAUDE.md). Dokumen handoff lintas-AI ada di [`docs/AI_HANDOFF.md`](docs/AI_HANDOFF.md). Panduan khusus [Google AI Studio](docs/GOOGLE_AI_STUDIO.md) menjelaskan impor GitHub, batas platform, prompt pembuka, dan aturan sinkronisasi. Semua AI wajib mempertahankan repo ini sebagai sumber kebenaran dan tidak membuat ulang aplikasi.

## Pengembangan & Pengujian

Ikuti tahapan pada [ROADMAP.md](ROADMAP.md) secara berurutan. Jangan menandai tahap selesai sebelum kriteria otomatis dan verifikasi perangkat yang relevan terpenuhi.

```sh
# Build dan uji sisi Android
./gradlew :app:assembleDebug :app:testDebugUnitTest

# Pemeriksaan sisi Rust (di host dengan Rust & NDK terpasang)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Dokumentasi detail kontrak JNI tersedia di [docs/android-native-bridge.md](docs/android-native-bridge.md). Catatan implementasi GPU tersedia di [docs/stage-1-gpu-abstraction.md](docs/stage-1-gpu-abstraction.md).
