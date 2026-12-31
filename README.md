# Animcraft

Studio animasi **2D-first** untuk Android, dengan mesin inti Rust dan kerangka aplikasi Android Kotlin/Jetpack Compose.

## Arsitektur
- Mesin inti: Rust (`crates/animcraft-core`).
- Batas library native Android: Rust `cdylib` (`crates/animcraft-android` → `libanimcraft_android.so`).
- Aplikasi Android dan integrasi platform: Kotlin + Jetpack Compose (`app/`, namespace `com.animcraft.app`).
- Target ABI native: `arm64-v8a` (`aarch64-linux-android`) dan `armeabi-v7a` (`armv7-linux-androideabi`).
- Fokus utama: produksi animasi 2D; 3D digunakan sebagai latar, objek, kamera, dan lingkungan pendukung.

## Status Saat Ini
**Tahap 0 — Fondasi proyek dan integrasi Android (Tahap 0.4: kerangka Android & konfigurasi ABI/JNI).**

- `app/build.gradle.kts` dikonfigurasi dengan `ndk.abiFilters` untuk `arm64-v8a` dan `armeabi-v7a`.
- `app/src/main/jniLibs/{arm64-v8a,armeabi-v7a}/` disiapkan untuk menampung `libanimcraft_android.so` hasil kompilasi Rust asli (tidak ada file `.so` palsu).
- `com.animcraft.app.NativeBridge` memuat `System.loadLibrary("animcraft_android")` dengan fallback Kotlin aman bila library native belum dibundel.

## Pengembangan & Pengujian
Ikuti tahapan pada [ROADMAP.md](ROADMAP.md) secara berurutan. Jangan memulai Tahap 1 sebelum kriteria Tahap 0 selesai dan JNI diuji dengan library Rust asli pada perangkat/emulator Android.

```sh
# Build dan uji sisi Android
./gradlew :app:assembleDebug :app:testDebugUnitTest

# Pemeriksaan sisi Rust (di host dengan Rust & NDK terpasang)
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Dokumentasi detail kontrak JNI tersedia di [docs/android-native-bridge.md](docs/android-native-bridge.md).
