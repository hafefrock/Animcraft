# Tahap 2 — Gambar Raster dan Sistem Layer

## Status

Model dokumen raster, riwayat global, dan kontrak JNI native telah ditambahkan. Renderer GLES2 dapat menerima hasil komposit dokumen raster melalui handle native. Integrasi visual editor Kotlin dan pengujian perangkat untuk alur menggambar/layer tetap menjadi gerbang validasi akhir Tahap 2.

## Model raster

- `RasterImage` menyimpan piksel RGBA8, empat byte per piksel.
- Urutan kanal: R, G, B, A.
- Urutan baris: atas ke bawah.
- Dimensi nol, overflow ukuran, buffer yang panjangnya tidak cocok, dan koordinat di luar gambar ditolak.
- Alokasi buffer gambar menggunakan reservasi fallible; kegagalan alokasi dikembalikan sebagai `RasterImageError::AllocationFailed`, bukan sengaja dipaksa panic.
- Penambahan layer meneruskan kegagalan alokasi sebagai `LayerStackError::ImageAllocationFailed`.

## Sistem layer

- `LayerStack` menyimpan ukuran kanvas dan daftar layer.
- Indeks 0 adalah layer paling bawah; layer baru ditambahkan di atas.
- Setiap `RasterLayer` memiliki ID stabil selama hidupnya di dalam stack, nama, visibilitas, opacity, dan gambar raster sendiri.
- Layer dapat ditambah, dihapus, dipindah, dan properti tampilannya diubah.
- `LayerCommand` merekam operasi tambah/hapus/pindah/rename/visibility/opacity untuk undo/redo.

## Brush dan stroke

- Brush berbentuk lingkaran dengan diameter 1–512 piksel.
- Stroke menginterpolasi titik awal dan akhir untuk menghindari celah.
- Koordinat stroke memakai ruang piksel dengan origin kiri atas.
- Piksel brush dikompositkan dengan source-over untuk RGBA non-premultiplied.
- `Brush::eraser` dan `Brush::eraser_with_strength` mengurangi alpha tujuan; penghapusan tetap tercatat dalam `StrokeCommand` sehingga dapat di-undo/redo.
- `draw_stroke` mengembalikan `StrokeCommand` berisi perubahan piksel sebelum/sesudah, bukan salinan seluruh gambar.

## Undo/redo

- `ProjectHistory` menyimpan satu urutan global untuk operasi stroke dan layer.
- `RasterDocument` mengatur operasi layer, stroke, compositing, undo, dan redo melalui satu API.
- Operasi baru setelah undo membuang cabang redo; kapasitas maksimum membuang perintah terlama.
- `UndoHistory` dan `LayerHistory` tetap tersedia sebagai API tingkat rendah/kompatibilitas.

## API utama

- `RasterImage`, `Rgba8`
- `LayerStack`, `RasterLayer`, `LayerId`
- `Brush`, `draw_stroke`, `StrokeCommand`
- `UndoHistory`, `LayerHistory`, `ProjectHistory`
- `RasterDocument`, `RasterDocumentError`

## Batasan saat ini

- Compositing seluruh layer RGBA8 tersedia dengan urutan bawah-ke-atas serta dukungan visibility dan opacity. `try_composite()` mengembalikan `Result` agar kegagalan alokasi dapat ditangani; `composite()` dipertahankan sebagai API kompatibilitas yang mengharapkan alokasi berhasil.
- Belum ada brush texture, pressure/tilt stylus, smoothing lanjutan, selection, atau fill tool.
- `ProjectHistory` menyediakan satu urutan undo/redo global untuk operasi stroke dan layer. Operasi yang dicatat harus sudah diterapkan ke stack; mutasi langsung di luar riwayat tidak otomatis dapat di-undo.
- Handle dokumen raster native memiliki registry terpisah dari presenter GLES2. ID dokumen dan layer bersifat opaque, positif, monotonik, dan tidak menggunakan alamat pointer.
- JNI menyediakan pembuatan/penghancuran dokumen, operasi layer, stroke/eraser, undo/redo, serta `nativeRasterRender` untuk compositing Rust dan upload texture GLES2. Operasi render wajib dijalankan pada thread pemilik presenter; operasi dokumen CPU diserialisasi oleh registry dokumen.
- Penyimpanan proyek persisten, input gesture/stylus dari UI, dan integrasi editor Kotlin belum selesai; kontrak JNI telah tersedia tetapi belum menjadi UI gambar siap pakai.
- Loop compositing sudah memakai iterasi buffer RGBA8 langsung untuk mengurangi overhead akses piksel; benchmark dan verifikasi kinerja kanvas resolusi besar belum dilakukan.
- Renderer menyediakan `TextureData::try_from_rgba8_slice` untuk menyalin RGBA8 dengan alokasi fallible. `nativeRasterRender` kini memanggil seam `upload_layer_stack`, mengompositkan layer di Rust, menyiapkan texture, lalu mengunggah dan menyajikannya melalui GLES2.

## Validasi

Jalankan:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
