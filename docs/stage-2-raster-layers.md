# Tahap 2 — Gambar Raster dan Sistem Layer

## Status

Implementasi ruang lingkup Tahap 2 dan pemeriksaan otomatis telah selesai. Renderer GLES2 (backend aktif saat Tahap 2) menerima hasil komposit dokumen raster melalui handle native. Skia adalah target graphics engine 2D berikutnya, tetapi belum terintegrasi dan tidak mengubah status/hasil Tahap 2. Editor menyediakan kanvas 2048×2048, brush dengan palet 8 warna dan ukuran kuas/penghapus yang dapat diatur, preview goresan, undo/redo, tambah/pilih/hapus layer, visibility, rename, reorder, opacity, zoom, Fit, serta Hand pan/pinch. Build APK dan CI Rust/native/Android lulus pada commit `71198b38a4bfcd80bddd1486c0ecd33d0a2d9634`. Status final perangkat tetap menunggu verifikasi APK commit tersebut.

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
- `draw_polyline` menggabungkan seluruh sampel satu gesture menjadi satu `StrokeCommand`, termasuk piksel yang tersentuh beberapa segmen, agar Undo membatalkan satu goresan utuh.

## Undo/redo

- `ProjectHistory` menyimpan satu urutan global untuk operasi stroke dan layer.
- `RasterDocument` mengatur operasi layer, stroke, compositing, undo, dan redo melalui satu API.
- Operasi baru setelah undo membuang cabang redo; kapasitas maksimum membuang perintah terlama.
- `UndoHistory` dan `LayerHistory` tetap tersedia sebagai API tingkat rendah/kompatibilitas.

## API utama

- `RasterImage`, `Rgba8`
- `LayerStack`, `RasterLayer`, `LayerId`
- `Brush`, `draw_stroke`, `draw_polyline`, `StrokeCommand`
- `UndoHistory`, `LayerHistory`, `ProjectHistory`
- `RasterDocument`, `RasterDocumentError`

## Batasan saat ini

- Compositing seluruh layer RGBA8 tersedia dengan urutan bawah-ke-atas serta dukungan visibility dan opacity. `try_composite()` mengembalikan `Result` agar kegagalan alokasi dapat ditangani; `composite()` dipertahankan sebagai API kompatibilitas yang mengharapkan alokasi berhasil.
- Belum ada brush texture, pressure/tilt stylus, smoothing lanjutan, selection, atau fill tool.
- `ProjectHistory` menyediakan satu urutan undo/redo global untuk operasi stroke dan layer. Operasi yang dicatat harus sudah diterapkan ke stack; mutasi langsung di luar riwayat tidak otomatis dapat di-undo.
- Handle dokumen raster native memiliki registry terpisah dari presenter GLES2. ID dokumen dan layer bersifat opaque, positif, monotonik, dan tidak menggunakan alamat pointer.
- JNI menyediakan pembuatan/penghancuran dokumen, operasi layer, stroke/eraser, undo/redo, serta `nativeRasterRender` untuk compositing Rust dan upload texture GLES2. Operasi render wajib dijalankan pada thread pemilik presenter; operasi dokumen CPU diserialisasi oleh registry dokumen.
- Penyimpanan/pembukaan proyek persisten, pressure/tilt stylus, selection, dan fill belum tersedia. Fitur tersebut bukan kriteria penerimaan Tahap 2 pada roadmap saat ini dan dicatat sebagai pekerjaan lanjutan. UI daftar/tambah/hapus/pilih/rename/reorder/visibility/opacity layer telah terhubung. Panel diagnostik Bridge tetap tersedia sebagai alat verifikasi native, terpisah dari workspace editor.
- Loop compositing sudah memakai iterasi buffer RGBA8 langsung untuk mengurangi overhead akses piksel; benchmark dan verifikasi kinerja kanvas resolusi besar belum dilakukan.
- Renderer menyediakan `TextureData::try_from_rgba8_slice` untuk menyalin RGBA8 dengan alokasi fallible. `nativeRasterRender` kini memanggil seam `upload_layer_stack`, mengompositkan layer di Rust, menyiapkan texture, lalu mengunggah dan menyajikannya melalui GLES2.

## Panel diagnostik Android

Pada tab **Bridge**, panel **Uji Dokumen Raster Native** menyediakan alur verifikasi dasar:

1. **Buat Dokumen Contoh** membuat kanvas 512×512, dua layer, dan dua stroke berwarna.
2. **Brush** menambahkan stroke baru ke layer aktif.
3. **Eraser** menghapus alpha pada layer aktif.
4. **Undo/Redo** menguji riwayat global dokumen.
5. **Tambah Layer** dan **Sembunyikan/Tampilkan Aksen** menguji operasi layer.
6. **Render Dokumen ke GLES2** mengirim hasil komposit ke Surface melalui thread pemilik renderer.

Controller menyimpan handle dokumen aktif sebagai mode render sehingga frame raster dikirim ulang ketika presenter dibuat kembali setelah pause/resume atau Surface recreation. Dokumen dihancurkan ketika panel diagnostik dilepas. Input gambar dengan sentuhan/stylus belum menjadi bagian dari panel ini.

## Validasi

Jalankan:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```


## Integrasi workspace editor — status dan gerbang akhir

Workspace editor awal berada di `app/src/main/java/com/animcraft/app/ui/screens/EditorScreen.kt`.

Yang sudah dihubungkan:
- Dokumen raster 2048×2048 dibuat melalui JNI dengan satu layer awal.
- Brush dan eraser mengumpulkan sampel selama satu gesture, lalu mengirimnya melalui `nativeRasterDrawPolyline` sebagai satu perintah riwayat; ukuran dapat diatur melalui slider 1–128 px. Brush menyediakan palet warna cepat 8 pilihan.
- Satu gesture brush/eraser menjadi satu langkah Undo/Redo, bukan satu langkah per segmen pointer. Brush memiliki preview saat jari bergerak; preview titik tunggal dan ujung/sambungan membulat didukung. Preview eraser belum dibuat karena preview warna solid akan menyesatkan pada kanvas transparan.
- Undo/redo memanggil history dokumen native.
- Tambah layer membuat layer native baru dan menjadikannya layer aktif. Layer dapat dipilih, dihapus (selama masih ada layer lain), disembunyikan/ditampilkan, diganti nama, dipindah urutan, dan diatur opacity-nya.
- Zoom tombol, Fit, serta Hand pan/pinch mengubah transformasi viewport; zoom pinch mempertahankan titik fokus gesture.
- Canvas tetap persegi dan memakai ukuran maksimum yang tersedia pada area kerja tanpa mendistorsi rasio.

Yang belum menjadi bagian tahap ini atau belum lengkap:
- Thumbnail dan penguncian layer belum tersedia; daftar layer, tambah/hapus, visibility, rename, reorder, dan opacity sudah dihubungkan.
- Penyimpanan/pembukaan dokumen proyek.
- Selection, transform, fill, pressure/tilt stylus, dan brush properties UI.
- Timeline dan playback animasi.

Checklist verifikasi perangkat untuk menerima Tahap 2:
1. Kanvas tampil dengan rasio 1:1 dan memenuhi area kerja yang tersedia.
2. Brush menggambar di lokasi yang disentuh pada zoom 100%.
3. Eraser menghapus pada lokasi yang disentuh.
4. Undo dan redo mengembalikan/menerapkan stroke dengan benar.
5. Tambah layer berhasil dan stroke berikutnya masuk ke layer baru.
6. Zoom tombol dan pinch tidak membuat koordinat gambar meleset.
7. Hand pan menggeser viewport; Fit mengembalikan posisi dan skala awal.
8. Rotasi layar, pause/resume, dan kembali ke editor tidak menyebabkan Surface atau dokumen crash.

Tahap 2 berstatus **implementasi dan CI selesai; verifikasi perangkat tertunda**. Setelah checklist di atas berhasil pada APK terbaru, Tahap 2 dapat ditandai selesai. CI hijau membuktikan pemeriksaan otomatis/build, bukan perilaku gesture dan rendering pada perangkat fisik.

## Pembaruan Kotlin/Compose (sesi Google AI Studio)

Perubahan terbatas pada lapisan Android Kotlin/Compose dan unit test JVM (kode Rust, kontrak JNI, dan workflow CI tidak diubah):
- `EditorScreen.kt`: memanggil `host.requestRasterRender(documentHandle)` saat memindahkan urutan layer naik/turun (sebelumnya perubahan urutan tidak langsung dirender ulang), menghindari pembacaan state layer lama saat mengubah opacity, membedakan ikon Penghapus (`AutoFixNormal`) dari tombol hapus layer, dan memperluas area sentuh kontrol aksi layer serta 8 pilihan warna menjadi minimal `48.dp`.
- `EditorStateLogic.kt` + `EditorLogicTest.kt`: memisahkan logika viewport zoom/pinch/Fit, pemetaan koordinat sentuh ke dokumen `2048×2048`, dan operasi state layer (termasuk pencegahan nama layer duplikat) agar dapat diuji di JVM.
- `AnimcraftCatalog.kt`, `RoadmapScreen.kt`, `BridgeScreen.kt`, `NativeBridge.kt` (KDoc), dan `strings.xml`: menyinkronkan tampilan 17 tahap (`0–16`), status faktual Tahap 0–2, serta daftar seluruh 21 simbol JNI.
- Pembersihan API Compose deprecated: `Icons.AutoMirrored.*.AltRoute`, `Icons.AutoMirrored.Filled.ArrowBack`, `EditorTool.entries`, dan `LocalClipboard`.
- Verifikasi lokal di lingkungan tanpa `cargo`/NDK/`.git`/perangkat: `compile_applet` berhasil dan `./gradlew :app:testDebugUnitTest` lulus **28/28** (`AnimcraftCoreTest`: 12, `EditorLogicTest`: 8, `GlesSurfaceControllerTest`: 8). Status verifikasi perangkat Tahap 2 tetap **tertunda** sampai perubahan ini disinkronkan ke GitHub, CI selesai, dan diuji di perangkat fisik.

