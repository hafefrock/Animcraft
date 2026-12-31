# Batas Native Android

## Status: Tahap 0.2.2 — antarmuka JNI awal

Crate `animcraft-android` adalah batas library native untuk aplikasi Android.
Crate ini menghasilkan `libanimcraft_android.so` melalui tipe keluaran
`cdylib`, dan bergantung pada `animcraft-core` untuk logika lintas platform.

## Kontrak Kotlin ↔ Rust

Kontrak awal yang disediakan:

- Paket Kotlin: `com.animcraft.app`
- Kelas Kotlin: `NativeBridge`
- Metode Kotlin: `external fun nativeProjectFormatVersion(): Int`
- Nama library: `animcraft_android`
- Simbol JNI: `Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion`
- Nilai balik: versi format proyek sebagai integer JNI (`jint`).

Contoh Kotlin yang cocok dengan simbol JNI tersebut:

```kotlin
package com.animcraft.app

class NativeBridge {
    companion object {
        init {
            System.loadLibrary("animcraft_android")
        }
    }

    external fun nativeProjectFormatVersion(): Int
}
```

Jika package atau nama kelas diubah di proyek Kotlin, simbol JNI juga harus
disesuaikan. Untuk tahap ini, pertahankan kontrak di atas agar kedua sisi cocok.

## Batasan tahap ini

- Binding hanya menyediakan pemeriksaan versi format proyek.
- Belum ada konfigurasi target Android/NDK; itu bagian tahap 0.3.
- Belum ada pemanggilan dari aplikasi Kotlin atau verifikasi perangkat.
- Build host dan unit test tidak membuktikan library sudah berjalan di Android.

## Pemeriksaan lokal

Jalankan dari direktori utama repository:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
