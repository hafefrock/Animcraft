# Batas Native Android

## Status: Tahap 0.3 — konfigurasi target Android

Crate `animcraft-android` adalah batas library native untuk aplikasi Android.
Crate ini menghasilkan `libanimcraft_android.so` melalui tipe keluaran
`cdylib`, dan bergantung pada `animcraft-core` untuk logika lintas platform.

## ABI dan target Rust

Animcraft menyiapkan dua target Android:

| ABI Android | Target Rust | Linker NDK |
|---|---|---|
| `arm64-v8a` | `aarch64-linux-android` | `aarch64-linux-android21-clang` |
| `armeabi-v7a` | `armv7-linux-androideabi` | `armv7a-linux-androideabi21-clang` |

API Android minimum untuk konfigurasi linker saat ini adalah 21. Konfigurasi
linker disimpan di `.cargo/config.toml`. CI Android native memasang NDK
`27.2.12479018` dan membangun kedua target secara terpisah.

## Build lokal

Pasang Android NDK dan pastikan direktori LLVM prebuilt NDK masuk ke `PATH`.
Kemudian pasang target Rust:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi
```

Di Linux x86_64, tambahkan direktori berikut ke `PATH` (sesuaikan lokasi SDK):

```sh
export PATH="$ANDROID_HOME/ndk/27.2.12479018/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
```

Build library untuk ARM64 dan ARM32:

```sh
cargo build --package animcraft-android --release --target aarch64-linux-android
cargo build --package animcraft-android --release --target armv7-linux-androideabi
```

Hasil yang diharapkan:

- `target/aarch64-linux-android/release/libanimcraft_android.so`
- `target/armv7-linux-androideabi/release/libanimcraft_android.so`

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

## Batasan dan validasi

- Binding hanya menyediakan pemeriksaan versi format proyek.
- Workflow CI menguji cross-compilation dan keberadaan file `.so`, bukan
  pemasangan atau pemanggilan JNI renderer di perangkat Android.
- Verifikasi pemanggilan Kotlin ↔ Rust pada perangkat/emulator masih diperlukan.
- Build host dan unit test tidak membuktikan library sudah berjalan di Android.

## Pemeriksaan host

Jalankan dari direktori utama repository:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
