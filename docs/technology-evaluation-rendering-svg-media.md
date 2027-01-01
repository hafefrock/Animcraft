# Evaluasi dan Arsitektur Rendering, SVG, dan Media Animcraft

Status: keputusan arsitektur target ditetapkan; implementasi/migrasi backend masih melalui prototype dan gerbang kompatibilitas. Renderer aktif Android tetap GLES2 sampai backend pengganti terbukti.

## Keputusan arsitektur

Animcraft menggunakan pemisahan tanggung jawab berikut:

- **Skia** menjadi target utama graphics engine 2D native untuk raster, vector/path, teks, compositing, brush rendering, dan hasil render scene.
- **FFmpeg** menjadi media pipeline untuk decoding/encoding video, audio, muxing, dan ekspor. FFmpeg bukan pengganti Skia untuk interaksi brush atau rendering editor.
- **HTML5 Canvas 2D API** menjadi API kompatibilitas/abstraksi drawing untuk plugin JavaScript. Ini bukan renderer kedua yang selalu aktif dan bukan browser/WebView wajib.
- **Rust** tetap menjadi core otoritatif untuk document, layer, history, scene, timeline, command validation, dan koordinasi pipeline.
- **JavaScript** menjadi control/extension plane untuk plugin, custom tools, effects, automation, dan Canvas-compatible drawing API.
- **Kotlin + Jetpack Compose** tetap menjadi UI dan integrasi lifecycle Android.
- **GLES2** tetap menjadi backend aktif/compatibility path selama prototype Skia dan migrasi belum melewati semua gerbang.

HTML Canvas API compatibility harus diterjemahkan menjadi command/path/image operations tervalidasi yang masuk ke Rust document/scene model. Adapter boleh memakai JavaScript untuk API surface, tetapi tidak boleh membuat bitmap readback/copy besar untuk setiap operasi jika dapat mengirim command/path secara langsung. Hasil drawing plugin harus ikut sistem undo/redo, layer, invalidation, dan ownership dokumen yang sama.

## Tujuan

Memilih komponen matang untuk mengurangi implementasi dari nol, tanpa mengorbankan Android ARM64/ARM32, arsitektur Rust, ukuran aplikasi, lisensi, performa, serta kemampuan animasi SVG yang dapat diedit.

## Skia

- `skia-safe` menyediakan binding Rust untuk Skia.
- Fitur Cargo `svg` menyediakan rendering dokumen SVG melalui `svg::Dom`.
- Fitur `skottie` menyediakan pemutaran animasi Lottie JSON; ini bukan mesin untuk menjalankan SMIL atau CSS Animation dari SVG.
- Fitur `gl` dan `vulkan` tersedia sebagai opsi backend GPU.
- Dokumentasi `rust-skia` mencantumkan binary Android siap pakai untuk ARM64 dan x86_64, bukan ARM32. Dokumentasi build Skia upstream menjelaskan target Android `arm` dan `arm64`; ARM32 mungkin memerlukan build dari sumber dan wajib dibuktikan.
- Skia adalah target graphics engine 2D utama, tetapi belum boleh menggantikan GLES2 sebelum prototype, ukuran binary, performa, lifecycle surface/context, dan kedua ABI lolos.
- Integrasi Skia harus dibungkus di belakang renderer interface Animcraft agar backend dapat diuji dan diganti tanpa mengubah document model.

## HTML5 Canvas API compatibility

- Canvas 2D adalah API drawing, bukan graphics engine mandiri. Animcraft menyediakan subset API yang terdokumentasi melalui JavaScript host.
- Prioritas API: state stack (`save`/`restore`), transform, path construction, fill/stroke, line styles, gradients, clipping, image drawing, text subset, dan compositing subset.
- Implementasi tidak wajib memakai browser DOM, HTML element, WebView, atau browser runtime.
- Canvas commands diterjemahkan menjadi operasi/path yang tervalidasi di Rust dan dirender oleh Skia.
- API harus mendokumentasikan perbedaan/unsupported features dibanding browser Canvas; jangan mengklaim full web compatibility.
- Plugin tidak boleh mendapat akses langsung ke GPU handle, native pointer, filesystem, network, atau raw renderer resource.
- Operasi Canvas dari plugin harus dijadwalkan di luar render thread dan dibatasi resource/time.

## FFmpeg media pipeline

- FFmpeg digunakan untuk decoding/encoding media, audio/video muxing, codec/filter pipeline, thumbnail/proxy generation bila dibutuhkan, dan ekspor final.
- FFmpeg tidak menjadi renderer interaktif brush/vector utama. Frame yang diekspor berasal dari hasil evaluasi scene/timeline dan renderer Animcraft, lalu diserahkan ke encoder FFmpeg.
- Untuk audio/video import, FFmpeg menghasilkan frame/audio sample yang kemudian dipresentasikan melalui media pipeline; ownership dan timestamp diselaraskan dengan timeline Animcraft.
- FFmpeg umumnya berada di bawah LGPL 2.1+, tetapi komponen opsional tertentu berlisensi GPL dan mengubah kewajiban distribusi jika diaktifkan.
- Jika dipakai, konfigurasi build harus eksplisit, audit codec/filter yang diaktifkan, serta dokumentasikan lisensi dan atribusi. Jangan mengaktifkan opsi GPL secara tidak sengaja.
- Pilih integrasi native yang dapat dibangun dan diuji untuk Android ARM64/ARM32; evaluasi ukuran APK, decoder/encoder availability, hardware acceleration, dan fallback perangkat.

## SVG dan vector animation

- `usvg` mem-parsing SVG menjadi tree terstruktur yang dinormalisasi; dukungan mencakup banyak fitur seperti gradient, clip, mask, filter, teks, dan gambar tertanam.
- `resvg` merender subset SVG statis dan berlisensi Apache-2.0 atau MIT.
- Keduanya tidak menyediakan playback animasi SVG; jangan memperlakukannya sebagai mesin animasi.
- SVG dapat berisi SMIL, CSS Animations/Transitions, serta manipulasi DOM/script. Skia SVG DOM dan resvg/usvg tidak otomatis menjalankan semua model tersebut.
- Simpan sumber SVG asli dan identitas/hierarki elemen yang relevan.
- Ubah SVG menjadi scene/element model Animcraft yang dapat diedit.
- Timeline/keyframe Animcraft menjadi model playback kanonis.
- Importer SMIL/CSS dilakukan bertahap; fitur tidak didukung harus dilaporkan, bukan diam-diam dibuang.
- Jangan mengeksekusi JavaScript dari SVG impor. Referensi eksternal harus dibatasi dan dikelola aman.

## Pipeline target

```text
Kotlin / Jetpack Compose
        |
        v
Rust Animcraft Core
  Project / Document / Layers / History / Timeline
  Extension API + Canvas 2D compatibility adapter
        |
        +----> JavaScript Runtime (plugins/tools/effects)
        |
        v
Animcraft Renderer Interface
        |
        +----> Skia 2D backend (target utama)
        |
        +----> GLES2 backend (existing fallback during migration)
        |
        v
Rendered frames / surfaces
        |
        +----> FFmpeg media pipeline (decode, encode, audio/video export)
```

## Matriks keputusan

| Area | Teknologi target | Peran |
|---|---|---|
| Native 2D graphics | Skia via `skia-safe` | Backend utama untuk gambar dan scene |
| Existing Android GPU | GLES2 | Backend aktif sampai migrasi lolos |
| JavaScript drawing API | HTML5 Canvas 2D-compatible API | API plugin, bukan browser renderer |
| Document/scene/timeline | Rust | Model dan operasi otoritatif |
| Scripting/extensions | JavaScript runtime (belum dipilih) | Tool, effects, automation |
| SVG parsing | usvg/resvg atau Skia SVG DOM | Dievaluasi berdasarkan editability dan fidelity |
| SVG animation | Timeline/keyframe Animcraft | Model playback kanonis |
| Video/audio | FFmpeg | Decode, encode, mux, export |
| Lottie | Skottie | Kandidat terpisah untuk Lottie |

## Status implementasi kontrak (2027-01-01)

- `animcraft-renderer::backend` menyediakan `RendererBackend` dan `RendererBackendKind` sebagai kontrak backend 2D. Ini belum merupakan implementasi Skia.
- `animcraft-renderer::canvas2d` menyediakan `Canvas2DCommand` dan `Canvas2DBatch` dengan validasi angka finite, alpha, ukuran, radius, batas jumlah command, dan pasangan save/restore. Ini belum terhubung ke JavaScript runtime, document/layer, atau renderer.
- `animcraft-media` menyediakan kontrak `VideoFrame`, `VideoExportConfig`, `Rational`, dan `VideoEncoder` dengan validasi dimensi, byte RGBA8, frame rate, dan bitrate. Ini belum merupakan FFmpeg adapter dan belum melakukan encoding.
- GLES2 tetap menjadi backend yang benar-benar aktif pada editor Android.
- Belum ada dependency Skia, FFmpeg, atau JavaScript runtime yang ditambahkan. Tidak ada klaim bahwa media decode/encode atau Canvas plugin sudah berjalan di aplikasi.

## Tahapan implementasi

1. Buat renderer abstraction/contract yang memisahkan scene commands dari backend aktif. **Kontrak dasar sudah ditambahkan; adapter konkret dan wiring masih tersisa.**
2. Prototype Skia minimal pada Android ARM64 dan ARM32 tanpa menghapus GLES2.
3. Ukur render correctness, latency, memory, binary/APK size, surface lifecycle, dan context recreation.
4. Buat Canvas-compatible API contract serta adapter JavaScript-to-Rust commands; **model command dan validasi batch dasar sudah ditambahkan**, adapter runtime, operasi path lengkap, dan wiring ke document/renderer masih tersisa.
5. Prototype FFmpeg media pipeline terpisah: **kontrak frame dan encoder dasar sudah ditambahkan**; berikutnya implementasikan FFmpeg adapter untuk decode sample media dan encode frame hasil renderer menjadi video, lalu audit lisensi dan ABI.
6. Setelah semua gerbang lulus, migrasikan renderer default ke Skia dan pertahankan fallback sesuai kebutuhan perangkat.
7. Integrasikan playback timeline dengan frame renderer dan FFmpeg export.

## Gerbang sebelum migrasi renderer/media

- Build native Android ARM64 dan ARM32.
- APK packaging untuk kedua ABI.
- Uji render di perangkat Android nyata.
- Uji surface resize, pause/resume, context loss/recreation, dan thread ownership.
- Perbandingan visual dan performa terhadap renderer saat ini.
- Pengukuran ukuran native library/APK dan penggunaan memori.
- Audit dependency serta lisensi transitive.
- Validasi Canvas API subset, command ordering, clipping, transform, compositing, dan undo/redo.
- Validasi FFmpeg codec/filter yang benar-benar disertakan dan jalur fallback perangkat.

## Referensi upstream

- Skia Android build: https://skia.org/docs/user/build/
- Rust bindings Skia: https://github.com/rust-skia/rust-skia
- skia-safe features: https://docs.rs/skia-safe/latest/skia_safe/
- resvg: https://github.com/linebender/resvg
- usvg: https://docs.rs/usvg/latest/usvg/
- SVG animation specification: https://www.w3.org/TR/SVG/animate/
- FFmpeg licensing: https://www.ffmpeg.org/legal.html
- HTML Canvas 2D API: https://developer.mozilla.org/en-US/docs/Web/API/CanvasRenderingContext2D
