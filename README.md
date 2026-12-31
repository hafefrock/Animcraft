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

**Tahap 0 selesai. Tahap 1 masih berjalan.** Jalur GLES2 native untuk rectangle, indexed batch, upload RGBA8, dan sampling tekstur sudah ada di repository. Rust CI, Android Native CI (ARM64/ARM32), dan Android APK Build berhasil pada commit `ad28b34` setelah workflow publikasi native diserialisasi. Implementasi native juga memperkuat validasi upload tekstur dan pembersihan resource ketika EGL context tidak dapat dibuat current. Verifikasi visual pada perangkat Android dan integrasi lifecycle renderer ke Kotlin tetap belum selesai.

Renderer Skia masih dievaluasi sebagai kandidat dan belum menggantikan GLES2. Evaluasi SVG dan media tersedia di [dokumen teknologi rendering/SVG/media](docs/technology-evaluation-rendering-svg-media.md). Evaluasi JavaScript runtime dan extension API tersedia di [dokumen arsitektur JavaScript](docs/javascript-runtime-extension-architecture.md). QuickJS-NG melalui rquickjs dan Boa masih kandidat prototype; belum ada engine JavaScript yang ditambahkan.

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
