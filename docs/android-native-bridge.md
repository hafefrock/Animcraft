# Batas Native Android

## Status: Tahap 1 — integrasi renderer dan pengujian perangkat dasar selesai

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

## JNI renderer dan lifecycle Surface

Kelas JNI `com.animcraft.app.NativeBridge` juga menyediakan simbol native
berikut untuk presenter GLES2:

- `nativeCreateGlesSurface(surface): Long` — membuat presenter dari Android `Surface`; nilai 0 berarti gagal.
- `nativeRenderClearFrame(handle, r, g, b, a): Boolean` — membersihkan dan menyajikan frame.
- `nativeRenderRect(handle, x, y, width, height, r, g, b, a): Boolean` — menggambar rectangle pada koordinat ternormalisasi dengan origin kiri atas.
- `nativeRenderBatch(handle, vertices, indices): Boolean` — menggambar indexed batch; tiap vertex berisi enam float `x, y, r, g, b, a`, posisi dalam NDC.
- `nativeUploadTextureRgba8(handle, width, height, pixels): Boolean` — mengunggah RGBA8 tightly packed.
- `nativeRenderTexture(handle, x, y, width, height): Boolean` — menggambar tekstur terakhir yang diunggah.
- `nativeDestroyGlesSurface(handle)` — menghancurkan presenter dan resource EGL/ANativeWindow.

Handle adalah ID opaque yang diverifikasi melalui registry native, bukan pointer.
Handle tidak valid, sudah dihancurkan, atau dipakai dari thread selain thread
pembuat akan ditolak. Seluruh operasi untuk satu presenter harus diserialisasi
pada thread render yang sama. Pemanggilan destroy dari thread yang salah tidak
menghancurkan presenter; pemanggil wajib menjadwalkan destroy pada thread
pemilik. Pemanggil juga harus menghentikan render sebelum destroy dan tidak
memakai handle sesudahnya.

Saat Surface dihancurkan, pause yang melepas Surface, atau Surface dibuat ulang:
1. Hentikan dan antrekan semua pekerjaan render pada thread pemilik.
2. Panggil `nativeDestroyGlesSurface` tepat satu kali pada thread tersebut.
3. Buang handle lama di sisi Kotlin.
4. Buat presenter baru hanya setelah menerima Surface valid yang baru.

Pemulihan EGL context secara in-place belum didukung.

## JNI dokumen raster (Tahap 2)

NativeBridge menyediakan kontrak dokumen raster berikut:

- nativeCreateRasterDocument(width, height, historyCapacity): Long dan nativeDestroyRasterDocument(handle).
- nativeRasterAddLayer(handle, name): Long, nativeRasterRemoveLayer, nativeRasterMoveLayer, nativeRasterRenameLayer, nativeRasterSetLayerVisibility, dan nativeRasterSetLayerOpacity.
- nativeRasterDrawStroke menerima ID layer, diameter brush, kanal RGBA 0–255, dua titik ruang piksel, dan flag eraser. Stroke diinterpolasi di native core.
- nativeRasterUndo(handle) dan nativeRasterRedo(handle) berbagi satu riwayat global untuk stroke dan operasi layer.
- nativeRasterRender(documentHandle, surfaceHandle, x, y, width, height) mengompositkan layer di Rust, mengunggah texture RGBA8, lalu menyajikannya melalui GLES2.

Handle dokumen memiliki registry terpisah dari handle presenter. Handle positif adalah ID opaque monotonik, bukan pointer. Registry menserialisasi akses CPU ke satu dokumen. Handle layer adalah ID opaque dalam ruang satu dokumen dan harus diperlakukan sebagai nilai yang tidak dapat ditebak atau diubah oleh UI. Handle dokumen wajib dihancurkan saat tidak lagi digunakan.

Operasi dokumen raster tidak membutuhkan EGL dan dapat dipanggil dari thread aplikasi yang sesuai; rendering tetap harus dijalankan pada thread pemilik presenter GLES2 yang sama dengan operasi Surface lainnya. Jangan memanggil nativeRasterRender dari thread UI jika presenter dimiliki render thread. nativeRasterRender mengembalikan false bila handle tidak valid, operasi compositing/upload gagal, atau Surface tidak dapat disajikan.
## Batasan dan validasi

- `nativeProjectFormatVersion()` tetap menjadi pemeriksaan versi format proyek.
- JNI renderer telah dihubungkan ke `NativeBridge.kt` melalui host Surface dan controller render Kotlin.
- Empat mode visual (clear, rectangle, indexed batch, RGBA8 texture) dilaporkan berhasil pada perangkat Android.
- Rotasi, pause/resume, navigasi tab, dan Surface/Presenter recreation dilaporkan berhasil.
- Pemulihan EGL context loss secara alami belum dipaksa dan diverifikasi terpisah; strategi pemulihan yang didukung adalah destroy lalu create presenter baru.
- Build CI tetap bukan pengganti pengujian perangkat nyata.

## Pemeriksaan host

Jalankan dari direktori utama repository:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
