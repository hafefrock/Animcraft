# Tahap 1 — GPU Abstraction dan Renderer 2D

## Subtahap 1.1 — Kontrak GPU dan geometri 2D backend-neutral

Status: kontrak dan geometri 2D tersedia serta diuji otomatis.

### Yang tersedia
- Crate Rust `animcraft-renderer`, terpisah dari core dan JNI.
- Kontrak GPU Vulkan/OpenGL ES, konfigurasi surface, kapabilitas, dan trait `GpuBackend`.
- Pemilihan backend otomatis memprioritaskan Vulkan lalu OpenGL ES; preferensi eksplisit tidak melakukan fallback diam-diam.
- Renderer 2D awal yang mengubah rectangle pixel-space menjadi empat vertex NDC dan enam indeks.

## Subtahap 1.2 — Android EGL/OpenGL ES surface bootstrap

Status: EGL/OpenGL ES 2.0, rectangle shader, indexed batch, upload tekstur RGBA8, dan sampling tekstur telah diimplementasikan pada sisi native. Cross-build CI terbaru berhasil; verifikasi perangkat dan lifecycle GPU masih wajib.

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

### Yang sudah diimplementasikan pada jalur batch/tekstur
- Jalur GLES2 menyediakan JNI `nativeRenderBatch` untuk mengunggah vertex berwarna dan indeks lalu menggambar satu batch indexed triangles per frame menggunakan VBO/IBO. Format vertex JNI adalah enam `float` berurutan: `x, y, r, g, b, a`; posisi NDC dan warna 0–1. Indeks dikonversi ke 16-bit agar kompatibel dengan OpenGL ES 2.0 tanpa ekstensi indeks 32-bit.
- Data JNI dikonversi menjadi `DrawFrame2D` lalu divalidasi dan dipaketkan melalui `DrawFrame2D::to_gles2_batch()` di crate `animcraft-renderer`.
- Jalur rectangle tunggal dan batch 2D GLES2 sama-sama mengaktifkan blending source-over untuk warna non-premultiplied.
- Upload tekstur RGBA8 melalui JNI `nativeUploadTextureRgba8` memvalidasi dimensi dan panjang byte, memeriksa `GL_MAX_TEXTURE_SIZE`, mengunggah ke objek `GL_TEXTURE_2D`, memeriksa error OpenGL setelah operasi upload, serta mengatur filter linear dan wrap clamp-to-edge. Status tekstur hanya ditandai valid jika operasi upload tidak menghasilkan error GL.
- Shader GLES2 dengan `sampler2D` dan koordinat UV telah ditambahkan. `nativeRenderTexture` menggambar tekstur terakhir yang diunggah pada bounds ternormalisasi dengan blending source-over.
- Satu tekstur dimiliki tiap presenter dan dilepas saat presenter dihancurkan.

### Batasan yang masih ada
- Upload dan sampling tekstur belum diverifikasi secara visual pada perangkat Android.
- Jalur upload membuang error GL lama secara terbatas, memeriksa query batas maksimum tekstur, memeriksa error setelah upload, dan membatalkan status tekstur valid ketika operasi gagal.
- Saat presenter dihancurkan, objek GL hanya dihapus jika context berhasil dibuat current. Jika context sudah tidak dapat dibuat current, EGL surface/context tetap dihancurkan dan referensi ANativeWindow dilepas; pelepasan context menjadi mekanisme pembersihan resource GL yang tersisa.
- Pemulihan context loss secara in-place belum tersedia. Kontrak aman saat ini adalah menghentikan pemakaian handle lama, menghancurkan presenter, lalu membuat presenter baru dari Surface yang valid.
- Jalur `eglMakeCurrent` dan `eglSwapBuffers` memeriksa error `EGL_CONTEXT_LOST`; setelah context hilang, presenter menolak frame berikutnya. Pemulihan yang didukung tetap dilakukan dengan menghancurkan handle lama lalu membuat presenter baru.
- Layer compositing penuh dan adapter Vulkan belum tersedia.
- Handle presenter adalah ID opaque yang diperiksa oleh registry native, bukan pointer mentah. Handle tidak dikenal atau sudah dihancurkan ditolak. Handle terikat pada thread pembuat EGL; operasi pada thread lain ditolak. Semua operasi pada satu presenter harus diserialisasi dan destroy harus dijalankan pada thread pemilik. Jangan menggunakan handle setelah `nativeDestroyGlesSurface`.
- Pause/resume atau pergantian Surface harus menghentikan render pada handle lama, menghancurkannya pada thread pemilik, lalu membuat handle baru saat Surface baru tersedia. Registry JNI menolak handle stale/double-destroy dan akses lintas-thread; pemanggil Kotlin tetap wajib menjamin urutan lifecycle ini.
- JNI baru belum ditambahkan ke `NativeBridge.kt`; integrasi Kotlin untuk surface, batch, dan tekstur belum dilakukan.
- Keberhasilan build tidak membuktikan frame tampil di perangkat; verifikasi perangkat tetap wajib.

## Subtahap 1.3 — Kontrak data tekstur CPU dan jalur upload GLES2

Status: tipe data tekstur RGBA8 backend-neutral beserta jalur upload/sampling GLES2 tersedia; validasi CPU diuji otomatis dan verifikasi visual perangkat masih tertunda.

### Yang diimplementasikan
- `TextureData` menyimpan dimensi, format, dan byte piksel secara owned.
- Format awal `Rgba8Unorm`: empat byte per piksel dengan urutan kanal R, G, B, A.
- Baris piksel disimpan berurutan dari atas ke bawah.
- Konstruktor menolak dimensi nol, perhitungan ukuran yang overflow, dan panjang buffer yang tidak tepat.
- API menyediakan akses dimensi, format, slice byte, dan pemindahan buffer tanpa salinan melalui `into_pixels()`.
- Adapter GLES2 menerima data tersebut melalui JNI dan mengunggahnya ke texture object; sampling dilakukan oleh shader khusus.

## Kriteria lanjutan

1. Penanganan error upload GL, validasi ukuran maksimum tekstur, dan pembersihan resource ketika context tidak dapat dibuat current telah diperkuat pada sisi native.
2. Sambungkan metode JNI ke lifecycle `SurfaceHolder.Callback` atau komponen surface setara di Kotlin; integrasi Kotlin dilakukan pada tahap yang dikoordinasikan terpisah.
3. Sambungkan dan verifikasi batch serta texture rendering pada perangkat Android.
4. Uji pause/resume, surface recreation, context loss, dan thread ownership. Strategi pemulihan yang didukung saat ini adalah destroy lalu create presenter baru, bukan pemulihan context in-place.
5. Verifikasi frame dan tekstur tampil benar pada perangkat Android nyata.
6. Evaluasi Skia sebagai kandidat renderer 2D tanpa menghapus jalur GLES2 sebelum prototype ARM64/ARM32, benchmark, dan uji perangkat berhasil.

## Validasi

Build CI hanya memvalidasi kompilasi lintas target. Render visual tetap memerlukan uji perangkat Android dengan `Surface` nyata.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
