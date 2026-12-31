# Animcraft

Studio animasi **2D-first** untuk Android, dengan mesin inti Rust dan kerangka aplikasi Android Kotlin/Jetpack Compose.

## Arsitektur
- Mesin inti: Rust (`crates/animcraft-core`).
- Renderer dan kontrak GPU: Rust (`crates/animcraft-renderer`).
- Batas library native Android: Rust `cdylib` (`crates/animcraft-android` → `libanimcraft_android.so`).
- Aplikasi Android dan integrasi platform: Kotlin + Jetpack Compose (`app/`, namespace `com.animcraft.app`).
- Target ABI native: `arm64-v8a` (`aarch64-linux-android`) dan `armeabi-v7a` (`armv7-linux-androideabi`).
- Fokus utama: produksi animasi 2D; 3D digunakan sebagai latar, objek, kamera, dan lingkungan pendukung.

## Status Saat Ini
**Tahap 0 selesai setelah validasi JNI langsung pada perangkat Android. Tahap 1 sedang berjalan — subtahap 1.1 (kontrak GPU dan geometri 2D backend-neutral).**

- `animcraft-renderer` mendefinisikan kontrak GPU untuk Vulkan/OpenGL ES dan konfigurasi surface.
- Renderer 2D awal menghasilkan draw-list quad berindeks dari rectangle pixel-space.
- Backend GPU Android, koneksi native surface, shader, dan presentasi frame belum diimplementasikan. Lihat [catatan Tahap 1](docs/stage-1-gpu-abstraction.md).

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

Dokumentasi detail kontrak JNI tersedia di [docs/android-native-bridge.md](docs/android-native-bridge.md).
