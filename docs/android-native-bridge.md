# Batas Native Android

## Status: Tahap 0.2.1

Crate `animcraft-android` adalah batas library native untuk aplikasi Android.
Crate ini memiliki dua tipe keluaran:

- `cdylib`: menghasilkan shared native library yang dapat dimuat Android.
- `rlib`: memungkinkan crate dipakai sebagai dependensi Rust saat pengembangan
  dan pengujian workspace.

Crate ini bergantung pada `animcraft-core`; logika proyek yang tidak bergantung
pada platform tetap berada di core.

## Yang belum termasuk

- Binding atau ekspor JNI: dikerjakan pada tahap 0.2.2.
- Target ABI Android dan konfigurasi NDK: dikerjakan pada tahap 0.3.
- Pemanggilan dari Kotlin dan validasi perangkat Android: dilakukan setelah
  kerangka aplikasi Android tersedia.

## Pemeriksaan lokal

Jalankan dari direktori utama repository:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```

Keberhasilan pemeriksaan host tidak membuktikan library sudah dapat dijalankan
pada perangkat Android. Validasi lintas target tetap wajib pada tahap 0.3.
