# Tahap 1 — GPU Abstraction dan Renderer 2D

## Subtahap 1.1 — Kontrak GPU dan geometri 2D backend-neutral

Status: kontrak dan geometri 2D tersedia serta diuji otomatis.

### Yang tersedia
- Crate Rust `animcraft-renderer`, terpisah dari core dan JNI.
- Kontrak GPU Vulkan/OpenGL ES, konfigurasi surface, kapabilitas, dan trait `GpuBackend`.
- Pemilihan backend otomatis memprioritaskan Vulkan lalu OpenGL ES; preferensi eksplisit tidak melakukan fallback diam-diam.
- Renderer 2D awal yang mengubah rectangle pixel-space menjadi empat vertex NDC dan enam indeks.

## Subtahap 1.2 — Android EGL/OpenGL ES surface bootstrap

Status: EGL/OpenGL ES 2.0 dan jalur gambar persegi panjang shader GLES2 telah diimplementasikan; cross-build CI dan verifikasi perangkat tetap wajib.

### Yang diimplementasikan
- Adapter Android khusus target `cfg(target_os = "android")`.
- Mengambil referensi `ANativeWindow` dari objek Java `Surface`.
- Membuat EGL display, konfigurasi RGBA8 window surface, dan context OpenGL ES 2.0.
- Menangani kegagalan setup dengan membersihkan resource yang telah dibuat.
- Menyediakan JNI untuk membuat presenter, membersihkan frame dengan warna solid, menggambar persegi panjang shader, melakukan `eglSwapBuffers`, dan menghancurkan presenter.
- Mengompilasi shader vertex/fragment GLES2 saat presenter dibuat dan menyimpan program selama lifecycle surface.
- Menggunakan VBO (`GL_ARRAY_BUFFER`) untuk mengunggah empat vertex rectangle per draw; tidak mengandalkan client-side vertex arrays.
- `nativeRenderRect` menerima x/y/width/height ternormalisasi (0–1) dengan titik asal kiri atas; kanal warna RGBA dijepit ke rentang 0–1.
- Presenter membaca ukuran aktual dari `ANativeWindow` pada setiap frame sehingga resize tercermin pada viewport.

### Batasan yang masih ada
- Jalur GLES2 menyediakan JNI `nativeRenderBatch` untuk mengunggah vertex berwarna dan indeks lalu menggambar satu batch indexed triangles per frame menggunakan VBO/IBO. Format vertex JNI adalah enam `float` berurutan: `x, y, r, g, b, a`; posisi NDC dan warna 0–1. Indeks dikonversi ke 16-bit agar kompatibel dengan OpenGL ES 2.0 tanpa ekstensi indeks 32-bit.
- Data JNI dikonversi menjadi `DrawFrame2D` lalu divalidasi dan dipaketkan melalui `DrawFrame2D::to_gles2_batch()` di crate `animcraft-renderer`. Adapter menghasilkan vertex interleaved enam-float dan indeks `u16`, serta menolak viewport/geometri/indeks tidak valid dan frame tanpa triangle. Warna 8-bit dari kontrak renderer dinormalisasi ke rentang 0–1 untuk shader GLES2.
- Jalur rectangle tunggal (`nativeRenderRect`) dan batch 2D GLES2 sama-sama mengaktifkan blending source-over untuk warna non-premultiplied: RGB memakai `SRC_ALPHA / ONE_MINUS_SRC_ALPHA`, sedangkan alpha memakai `ONE / ONE_MINUS_SRC_ALPHA`. State blending dinonaktifkan kembali setelah draw agar tidak bocor ke operasi render berikutnya.
- Upload tekstur RGBA8 melalui JNI `nativeUploadTextureRgba8` telah ditambahkan. Backend memvalidasi dimensi dan panjang byte, mengunggah ke objek `GL_TEXTURE_2D`, dan mengatur filter linear serta wrap clamp-to-edge.
- Shader GLES2 dengan `sampler2D` dan koordinat UV telah ditambahkan. `nativeRenderTexture` menggambar tekstur terakhir yang berhasil diunggah pada bounds ternormalisasi dengan blending source-over. Satu tekstur dimiliki tiap presenter dan dilepas saat presenter dihancurkan.
- Upload dan sampling tekstur belum diverifikasi pada perangkat Android; status GL/error dan batas maksimum ukuran tekstur perangkat masih perlu ditangani sebelum dianggap selesai.
- Layer compositing penuh dan adapter Vulkan belum tersedia.
- Handle presenter harus dipakai secara serial pada thread render dan dihancurkan tepat satu kali. Integrasi Kotlin harus mengatur lifecycle `Surface` dan pemanggilan native pada thread yang sama.
- JNI baru belum ditambahkan ke `NativeBridge.kt`; kontrak Kotlin akan disambungkan setelah cross-build native lolos.
- Keberhasilan build tidak membuktikan frame tampil di perangkat; verifikasi perangkat tetap wajib.

## Kriteria lanjutan
1. Sambungkan metode JNI ke lifecycle `SurfaceHolder.Callback` atau komponen surface yang setara di Kotlin.
2. Sambungkan `NativeBridge.nativeRenderBatch` di Kotlin dan konversi `DrawFrame2D` ke format enam-float/indeks; verifikasi batch di perangkat.
3. Tambahkan texture upload, blending, dan pengujian render untuk geometri/layer.
4. Tangani pause/resume, surface recreation, dan thread ownership.
5. Verifikasi frame tampil di perangkat Android.

## Validasi

Build CI hanya memvalidasi kompilasi lintas target. Render visual tetap memerlukan uji perangkat Android dengan `Surface` nyata.
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```


## Subtahap 1.3 — Kontrak data tekstur CPU

Status: tipe data tekstur RGBA8 backend-neutral tersedia dan diuji otomatis; upload ke GPU belum diimplementasikan.

### Yang diimplementasikan
- `TextureData` menyimpan dimensi, format, dan byte piksel secara owned.
- Format awal `Rgba8Unorm`: empat byte per piksel dengan urutan kanal R, G, B, A.
- Baris piksel disimpan berurutan dari atas ke bawah.
- Konstruktor menolak dimensi nol, perhitungan ukuran yang overflow, dan panjang buffer yang tidak tepat.
- API menyediakan akses dimensi, format, slice byte, dan pemindahan buffer tanpa salinan melalui `into_pixels()`.

### Batasan
- Ini baru validasi data CPU; belum membuat objek texture GPU, belum melakukan upload GLES2, dan belum menambahkan sampling ke shader.
- Batas ukuran maksimum perangkat harus diperiksa oleh backend GPU ketika upload benar-benar ditambahkan.
