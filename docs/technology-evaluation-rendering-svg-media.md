# Evaluasi Teknologi Rendering, SVG, dan Media

Status: evaluasi awal berbasis dokumentasi upstream. Belum ada dependency baru yang ditambahkan dan belum ada keputusan final untuk mengganti backend GLES yang sudah ada.

## Tujuan

Memilih komponen matang untuk mengurangi implementasi dari nol, tanpa mengorbankan Android ARM64/ARM32, arsitektur Rust, ukuran aplikasi, lisensi, dan kemampuan animasi SVG yang dapat diedit.

## Temuan utama

### Skia

- `skia-safe` menyediakan binding Rust untuk Skia.
- Fitur Cargo `svg` menyediakan rendering dokumen SVG melalui `svg::Dom`.
- Fitur `skottie` menyediakan pemutaran animasi Lottie JSON; ini bukan mesin untuk menjalankan SMIL atau CSS Animation dari SVG.
- Fitur `gl` dan `vulkan` tersedia sebagai opsi backend GPU.
- Dokumentasi `rust-skia` mencantumkan binary Android siap pakai untuk ARM64 dan x86_64, bukan ARM32. Dokumentasi build Skia upstream sendiri menjelaskan target Android `arm` dan `arm64`; karena itu ARM32 mungkin memerlukan build dari sumber dan harus dibuktikan dalam CI.
- Skia adalah kandidat kuat renderer 2D utama, tetapi belum boleh menggantikan renderer GLES saat ini sebelum prototype, ukuran binary, performa, lifecycle surface/context, dan kedua ABI lolos.

### SVG statis: usvg/resvg

- `usvg` mem-parsing SVG menjadi tree terstruktur yang dinormalisasi: atribut dan referensi diselesaikan, bentuk menjadi path, dan dukungan mencakup banyak fitur seperti gradient, clip, mask, filter, teks, serta gambar tertanam.
- `resvg` merender subset SVG statis dan berlisensi Apache-2.0 atau MIT.
- Keduanya secara eksplisit tidak menyediakan playback animasi SVG; jangan memperlakukan resvg/usvg sebagai mesin animasi.
- Keduanya layak dievaluasi sebagai parser/normalizer atau fallback untuk impor SVG statis. Untuk menjaga elemen dapat diedit dan dianimasikan, Animcraft harus tetap menyimpan representasi dokumen sumber/scene dengan identitas elemen, bukan hanya hasil raster.

### Animasi SVG

SVG dapat berisi animasi deklaratif SMIL (misalnya `animate`, `set`, `animateMotion`, `animateTransform`), CSS Animations/Transitions, serta manipulasi DOM/script. Skia SVG DOM dan resvg/usvg tidak otomatis menjalankan model-model tersebut.

Arah arsitektur yang disarankan:
1. Simpan sumber SVG asli dan identitas/hierarki elemen yang relevan.
2. Ubah SVG menjadi scene/element model Animcraft yang dapat diedit.
3. Gunakan timeline dan sistem keyframe Animcraft sebagai model playback kanonis.
4. Bangun importer untuk subset SMIL dan CSS yang didokumentasikan; konversikan animasi yang didukung menjadi track/keyframe Animcraft.
5. Unsupported features harus dilaporkan saat import, bukan diam-diam dibuang.
6. Path morph memerlukan pemeriksaan kompatibilitas struktur segmen path; tidak semua pasangan path dapat diinterpolasi secara langsung.
7. Jangan mengeksekusi JavaScript dari SVG impor. Referensi eksternal harus dibatasi/dikelola secara aman.

SVG animation menjadi fitur produksi Animcraft, bukan sekadar rasterisasi SVG. Kompatibilitas penuh dengan seluruh standar SVG/SMIL/CSS tidak dijanjikan sebelum pengujian dan implementasi terukur.

### FFmpeg

- FFmpeg umumnya berada di bawah LGPL 2.1+, tetapi komponen opsional tertentu berlisensi GPL dan mengubah kewajiban distribusi jika diaktifkan.
- Jika dipakai, konfigurasi build harus eksplisit, audit codec/filter yang diaktifkan, serta dokumentasikan lisensi dan atribusi. Jangan mengaktifkan opsi GPL secara tidak sengaja.
- Evaluasi integrasi FFmpeg dilakukan menjelang fitur impor/ekspor media, bukan sebagai dependency renderer 2D tahap awal.

## Keputusan sementara

| Area | Kandidat | Keputusan |
|---|---|---|
| 2D rendering | Skia via `skia-safe` | Kandidat utama; wajib prototype ARM64 + ARM32 dan benchmark |
| SVG static parsing | usvg/resvg atau Skia SVG DOM | Bandingkan akurasi, struktur editable, ukuran, dan performa |
| SVG animation | Timeline/keyframe Animcraft | Dibangun sebagai sistem Animcraft; importer SMIL/CSS bertahap |
| Lottie | Skottie | Kandidat playback/import Lottie terpisah dari SVG |
| GPU | Vulkan/OpenGL ES melalui backend yang teruji | Pilih per kemampuan perangkat; jangan memaksakan Vulkan |
| Video/audio | FFmpeg | Evaluasi saat tahap media/export dengan konfigurasi LGPL yang diaudit |

## Gerbang sebelum migrasi renderer

Tidak boleh mengganti atau menghapus jalur GLES yang ada sebelum semua hal berikut dibuktikan:
- Build native Android ARM64 dan ARM32.
- APK packaging untuk kedua ABI.
- Uji render di perangkat Android nyata.
- Uji surface resize, pause/resume, context loss/recreation, dan thread ownership.
- Perbandingan visual dan performa terhadap renderer saat ini.
- Pengukuran ukuran native library/APK.
- Audit dependency dan lisensi transitive.

## Referensi upstream

- Skia Android build: https://skia.org/docs/user/build/
- Rust bindings Skia: https://github.com/rust-skia/rust-skia
- skia-safe features: https://docs.rs/skia-safe/latest/skia_safe/
- resvg: https://github.com/linebender/resvg
- usvg: https://docs.rs/usvg/latest/usvg/
- SVG animation specification: https://www.w3.org/TR/SVG/animate/
- FFmpeg licensing: https://www.ffmpeg.org/legal.html
