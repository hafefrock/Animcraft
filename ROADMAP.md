# Roadmap Animcraft

Dokumen ini adalah urutan resmi pengembangan. Pekerjaan dilakukan berurutan; tahap berikutnya tidak dimulai sebelum kriteria tahap aktif terpenuhi atau pengecualian teknis dicatat.

## Prinsip produk

Animcraft adalah studio animasi Android dengan pendekatan **2D-first**. Konten karakter, gambar, rig, timeline, dan komposisi utama adalah 2D. Fitur 3D berperan sebagai latar, objek, kamera, dan lingkungan pendukung produksi 2D.

SVG adalah format aset animasi, bukan hanya format gambar vector. Animcraft menargetkan impor elemen SVG yang tetap dapat diedit, konversi animasi SVG yang didukung ke timeline/keyframe Animcraft, serta playback dan rendering vector. Batas kompatibilitas SVG/SMIL/CSS akan didokumentasikan secara eksplisit.

JavaScript adalah bahasa scripting dan ekstensi resmi Animcraft untuk plugin, automation, animation scripting, tool, efek, dan ekstensi. JavaScript berjalan di atas API host yang terversi; Rust tetap menjadi core otoritatif dan Kotlin tetap menjadi UI/platform Android.

## Status pengerjaan

- Tahap 0: selesai; integrasi JNI Rust telah dijalankan dan mengembalikan format proyek v1 pada perangkat Android.
- Tahap 1: selesai untuk cakupan build, integrasi, dan pengujian perangkat yang dilaporkan. Renderer GLES2 native telah dihubungkan ke Kotlin. Empat mode visual (clear, rectangle, indexed batch, RGBA8 texture) serta rotasi, pause/resume, navigasi tab, dan Surface/Presenter recreation berhasil diuji pada perangkat. Pemulihan EGL context loss yang terjadi secara alami belum dipaksa dan diverifikasi terpisah. Lihat `docs/stage-1-gpu-abstraction.md` dan `docs/android-native-bridge.md`.
- Tahap 2: implementasi kriteria raster/layer telah selesai. Editor menyediakan kanvas 2048×2048, brush/eraser, palet warna, ukuran kuas, preview brush, undo/redo, tambah/pilih/hapus/rename/reorder/visibility/opacity layer, zoom, Fit, dan Hand pan/pinch. CI Rust, Android Native, dan Android APK lulus pada commit `71198b38a4bfcd80bddd1486c0ecd33d0a2d9634`. Status penerimaan akhir menunggu verifikasi APK terbaru di perangkat untuk akurasi stroke/eraser, history, layer aktif, zoom/pan/Fit, serta lifecycle Surface. Penyimpanan proyek persisten, selection, fill, pressure/tilt, dan timeline bukan kriteria Tahap 2 dan dicatat untuk tahap pengembangan berikutnya. Lihat `docs/stage-2-raster-layers.md` dan `CLAUDE.md`.
- Tahap 3–14 (model inti Rust): modul pure-`std` telah ditulis di `animcraft-core` (`project_format`, `timeline`, `keyframe`, `vector`, `rig`, `mesh`, `scene3d`, `compositor`, `effects`, `audio`, `scripting`) dan `animcraft-media` (`pipeline`). Native `.so` ARM64 (`649.904` byte) dan ARM32 (`457.176` byte) telah dibangun ulang oleh CI (1 Januari 2027, 12:50) dengan 21/21 simbol JNI utuh. **Belum** ditandai selesai karena integrasi JNI/UI, hasil `rust-ci.yml`, dan uji perangkat masih menunggu.
- Pratinjau UI Kotlin (Tahap 3 & 15): navigasi Home / Editor / Settings telah disederhanakan, editor bertema studio gelap/terang bergaya kanvas maksimal telah diterapkan, dan panel **Timeline Pratinjau** interaktif lokal (`12/24/30 fps`, Loop/Sekali, exposure cel, onion skin) tersedia tanpa sinkronisasi piksel per-frame ke Rust JNI.
- Workflow GitHub Actions: disederhanakan menjadi 3 workflow otomatis (`rust-ci.yml`, `android-native-ci.yml`, `android-apk.yml`); `full-verify.yml` yang redundan dihapus.
- Arsitektur rendering/media: Skia ditetapkan sebagai target graphics engine 2D native; FFmpeg untuk decode/encode audio-video dan ekspor; HTML5 Canvas 2D-compatible API untuk drawing dari ekstensi JavaScript. Rust tetap menjadi core otoritatif, Kotlin menjadi UI Android. GLES2 tetap backend aktif sampai migrasi Skia lolos seluruh gerbang. Rincian dan urutan implementasi ada di `docs/technology-evaluation-rendering-svg-media.md`.
- JavaScript: arsitektur runtime, API ekstensi, dan kandidat engine dicatat di `docs/javascript-runtime-extension-architecture.md`. QuickJS-NG melalui rquickjs dan Boa masih kandidat prototype; belum ada engine atau dependency yang ditambahkan.
- Tahap 16: belum dimulai.

## Dokumen handoff dan status CI

- Panduan lintas-AI (Claude, Gemini, dan AI coding lain): `docs/AI_HANDOFF.md`.
- Panduan Google AI Studio Build dan sinkronisasi GitHub: `docs/GOOGLE_AI_STUDIO.md`.
- Commit kode dasar `2892e20a8574f289e10722ad77a81d90b727656b` telah lulus Rust CI, Android Native CI, dan Android APK Build pada 1 Januari 2027. Hasil: [Rust CI](https://github.com/hafefrock/Animcraft/actions/runs/53134044978), [Android Native CI](https://github.com/hafefrock/Animcraft/actions/runs/53134044972), [APK Build](https://github.com/hafefrock/Animcraft/actions/runs/53134044939). Periksa workflow terbaru sebelum menganggap commit tersebut masih HEAD.

## Tahapan

| Tahap | Nama | Kriteria utama |
|---:|---|---|
| 0 | Fondasi proyek dan integrasi Android | Struktur repo, workspace Rust, kerangka Android, CI dasar, dan dokumentasi build tervalidasi |
| 1 | Abstraksi GPU dan renderer 2D | GLES2 aktif saat ini; renderer interface disiapkan agar Skia dapat menjadi backend utama setelah prototype ARM64/ARM32, surface lifecycle, visual/performance parity, packaging, dan uji perangkat lulus |
| 2 | Gambar raster dan sistem layer | Kanvas raster, brush dasar, layer, undo/redo |
| 3 | Timeline dan frame-by-frame | Timeline, frame, exposure sheet, onion skin |
| 4 | Keyframe dan tween | Keyframe, interpolasi, easing, playback; model track dapat menggerakkan properti elemen SVG |
| 5 | Renderer vektor dan SVG animation | Path, stroke, fill, transformasi, impor SVG yang editable, identitas/hierarki elemen, playback SVG melalui timeline Animcraft, importer subset SMIL/CSS, serta laporan fitur yang tidak didukung |
| 6 | Bone rigging dan IK | Skeleton 2D, parent bone, inverse kinematics |
| 7 | Deformasi mesh | Mesh karakter, weight, deformasi |
| 8 | Renderer 3D | Import glTF/GLB, mesh, material, depth |
| 9 | Kamera dan lingkungan 3D | Kamera, transformasi scene, pencahayaan pendukung |
| 10 | Kompositor hybrid | Penggabungan layer 2D dan scene 3D |
| 11 | Efek visual | Efek 2D dan compositing nodes |
| 12 | Audio dan lip-sync | Audio timeline, waveform, sinkronisasi mulut |
| 13 | Ekspor video | Render frame melalui renderer Animcraft, FFmpeg media pipeline, audio/video encoding dan muxing, ekspor video |
| 14 | JavaScript runtime dan extension API | Engine terpilih setelah prototype Android ARM64/ARM32; plugin sandbox/capabilities; API terversi untuk project, scene, timeline, SVG, tools, effects, events, dan declarative UI contributions; TypeScript declarations dan dokumentasi |
| 15 | UI editor lengkap | Workspace editor, panel, tool, timeline, manajemen aset, serta UI extension yang dirender Kotlin |
| 16 | Optimasi dan stabilisasi | Kinerja, kompatibilitas perangkat, crash testing, keamanan plugin, rilis |

## Gerbang pemilihan library

- Skia adalah target renderer 2D utama. Migrasi bukan berarti langsung menghapus GLES2: prototype ARM64/ARM32, ukuran binary, performa, lifecycle GPU, visual parity, dan uji perangkat wajib lulus terlebih dahulu.
- usvg/resvg hanya diperlakukan sebagai kandidat parsing/rendering SVG statis; keduanya bukan mesin playback animasi SVG.
- Timeline/keyframe Animcraft adalah model playback kanonis. Importer SMIL/CSS dilakukan bertahap dan tidak mengeksekusi script SVG.
- Skottie dapat dievaluasi untuk Lottie, terpisah dari SVG.
- FFmpeg menjadi target media pipeline untuk decoding/encoding video, audio, muxing, dan ekspor; bukan renderer interaktif brush/vector. Audit konfigurasi dan lisensi LGPL/GPL wajib dilakukan sebelum dependency dimasukkan.
- QuickJS-NG melalui rquickjs adalah kandidat pertama untuk prototype JavaScript; Boa menjadi pembanding. Keduanya wajib lulus build ARM64/ARM32, uji ECMAScript, batas resource, pengujian permission, performa, dan ukuran binary sebelum keputusan produksi.
- JavaScript hanya menjadi control/extension layer. HTML5 Canvas 2D-compatible API disediakan sebagai API drawing plugin dan diterjemahkan menjadi command tervalidasi di Rust; tidak perlu browser/WebView dan tidak mengklaim kompatibilitas Canvas penuh. Render loop, GPU, project state, dan operasi berat tetap berada di Rust/native.
- Jalur GLES2 yang sudah ada tidak boleh dihapus sebelum pengganti lolos semua gerbang kompatibilitas dan uji.

## Definisi selesai

Setiap tahap harus memiliki:
1. Implementasi sesuai ruang lingkup tahap.
2. Pengujian otomatis yang relevan.
3. Pemeriksaan GitHub Actions yang berhasil.
4. Catatan keterbatasan dan keputusan teknis.
5. Verifikasi manual pada Android ketika tahap menyentuh perangkat atau GPU.

Status tidak boleh ditandai selesai hanya karena kode sudah di-commit.
