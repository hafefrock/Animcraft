# Tahap 2 — Gambar Raster dan Sistem Layer

## Status

Implementasi fondasi core dimulai. API ini masih berupa model data Rust dan belum dihubungkan ke UI Kotlin atau pipeline GPU.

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

- `LayerCommand`, `LayerHistory`
- `UndoHistory` menyimpan perintah stroke dengan kapasitas maksimum yang ditentukan saat dibuat.
- Undo dan redo menerapkan kembali perubahan piksel.
- Stroke baru setelah undo membuang cabang redo.
- Saat kapasitas terlampaui, perintah terlama dibuang.
- `LayerHistory` menyimpan riwayat operasi layer terpisah dari `UndoHistory` untuk stroke.

## API utama

- `RasterImage`, `Rgba8`
- `LayerStack`, `RasterLayer`, `LayerId`
- `Brush`, `draw_stroke`, `StrokeCommand`
- `UndoHistory`, `LayerHistory`, `ProjectHistory`

## Batasan saat ini

- Compositing seluruh layer RGBA8 tersedia dengan urutan bawah-ke-atas serta dukungan visibility dan opacity. `try_composite()` mengembalikan `Result` agar kegagalan alokasi dapat ditangani; `composite()` dipertahankan sebagai API kompatibilitas yang mengharapkan alokasi berhasil.
- Belum ada brush texture, pressure/tilt stylus, smoothing lanjutan, selection, atau fill tool.
- `ProjectHistory` menyediakan satu urutan undo/redo global untuk operasi stroke dan layer. Operasi yang dicatat harus sudah diterapkan ke stack; mutasi langsung di luar riwayat tidak otomatis dapat di-undo.
- Model raster belum memiliki handle dokumen native yang terhubung ke JNI; upload texture GLES2 masih menerima buffer RGBA8 dari sisi Kotlin. Penyimpanan proyek dan UI Android juga belum dihubungkan ke model raster.
- Loop compositing sudah memakai iterasi buffer RGBA8 langsung untuk mengurangi overhead akses piksel; benchmark dan verifikasi kinerja kanvas resolusi besar belum dilakukan.
- Renderer menyediakan `TextureData::try_from_rgba8_slice` untuk menyalin RGBA8 dengan alokasi fallible. Backend Android memiliki seam native `upload_layer_stack`, yang mengompositkan `LayerStack` di Rust lalu mengirim hasilnya ke upload GLES2. Seam ini belum dipanggil JNI karena registry/handle dokumen raster belum dibuat; bridge Kotlin saat ini tetap memakai upload buffer RGBA8.

## Validasi

Jalankan:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
