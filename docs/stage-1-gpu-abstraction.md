# Tahap 1 — GPU Abstraction dan Renderer 2D

## Subtahap 1.1 — Kontrak GPU dan geometri 2D backend-neutral

Status: kontrak dan geometri 2D tersedia serta diuji otomatis.

### Yang tersedia
- Crate Rust `animcraft-renderer`, terpisah dari core dan JNI.
- Kontrak GPU Vulkan/OpenGL ES, konfigurasi surface, kapabilitas, dan trait `GpuBackend`.
- Pemilihan backend otomatis memprioritaskan Vulkan lalu OpenGL ES; preferensi eksplisit tidak melakukan fallback diam-diam.
- Renderer 2D awal yang mengubah rectangle pixel-space menjadi empat vertex NDC dan enam indeks.

## Subtahap 1.2 — Android EGL/OpenGL ES surface bootstrap

Status: implementasi awal ditambahkan; menunggu hasil cross-build CI dan verifikasi perangkat.

### Yang diimplementasikan
- Adapter Android khusus target `cfg(target_os = "android")`.
- Mengambil referensi `ANativeWindow` dari objek Java `Surface`.
- Membuat EGL display, konfigurasi RGBA8 window surface, dan context OpenGL ES 2.0.
- Menangani kegagalan setup dengan membersihkan resource yang telah dibuat.
- Menyediakan JNI untuk membuat presenter, membersihkan frame dengan warna solid, melakukan `eglSwapBuffers`, dan menghancurkan presenter.
- Presenter membaca ukuran aktual dari `ANativeWindow` pada setiap frame sehingga resize tercermin pada viewport.

### Batasan yang masih ada
- Ini adalah bootstrap surface dan clear/present, belum menggambar geometri dari `DrawFrame2D`.
- Belum ada shader 2D, VBO/IBO, texture upload, atau adapter Vulkan.
- Handle presenter harus dipakai secara serial pada thread render dan dihancurkan tepat satu kali. Integrasi Kotlin harus mengatur lifecycle `Surface` dan pemanggilan native pada thread yang sama.
- JNI baru belum ditambahkan ke `NativeBridge.kt`; kontrak Kotlin akan disambungkan setelah cross-build native lolos.
- Keberhasilan build tidak membuktikan frame tampil di perangkat; verifikasi perangkat tetap wajib.

## Kriteria lanjutan
1. Sambungkan metode JNI ke lifecycle `SurfaceHolder.Callback` atau komponen surface yang setara di Kotlin.
2. Tambahkan shader GLES2 dan upload vertex/index dari draw-list 2D.
3. Gambar geometri 2D sungguhan, bukan hanya clear color.
4. Tangani pause/resume, surface recreation, dan thread ownership.
5. Verifikasi frame tampil di perangkat Android.

## Validasi
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
