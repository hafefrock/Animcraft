# Animcraft — AI Handoff (Claude, Gemini, dan AI coding lain)

Tanggal handoff: 2027-01-01  
Repository kanonis: https://github.com/hafefrock/Animcraft  
Branch kerja: `main`  
Commit dasar yang telah diverifikasi CI: `2892e20a8574f289e10722ad77a81d90b727656b`

## Instruksi utama untuk AI penerus

Anda melanjutkan proyek yang sudah ada. **Jangan membuat ulang aplikasi, jangan mengganti stack, dan jangan menganggap repo kosong.** Mulai dengan membaca seluruh dokumen berikut dan memeriksa branch `main`:

1. `README.md`
2. `ROADMAP.md`
3. `CLAUDE.md` (aturan engineering proyek berlaku untuk semua AI, bukan hanya Claude)
4. `docs/stage-2-raster-layers.md`
5. `docs/technology-evaluation-rendering-svg-media.md`
6. `docs/javascript-runtime-extension-architecture.md`

Gunakan repository GitHub ini sebagai sumber kebenaran. Periksa commit terkini sebelum mengubah file. Jangan menimpa perubahan orang lain atau melakukan force push. Buat perubahan kecil, teruji, dan commit ke branch yang disepakati. Jika akses GitHub tidak tersedia, jelaskan batasannya dan berikan patch yang jelas; jangan mengaku sudah mengubah repo.

## Tujuan produk

Animcraft adalah editor/Studio animasi Android **2D-first**. 2D adalah konten utama; 3D nantinya berfungsi sebagai objek, latar, kamera, dan lingkungan pendukung produksi 2D. Sasaran UI: modern, sederhana, mudah dipahami, fokus pada kanvas, dengan pola interaksi editor gambar/animasi yang familier tanpa menyalin identitas produk lain.

## Arsitektur yang sudah diputuskan

- **Rust**: core otoritatif untuk project/document, raster, layer, history, scene, timeline, validasi command, dan pekerjaan berat.
- **Kotlin + Jetpack Compose**: UI Android dan lifecycle platform.
- **JNI**: batas Kotlin ↔ Rust. Signature Kotlin, simbol JNI, tipe data, ownership, dan thread harus selalu cocok.
- **GLES2**: renderer Android yang benar-benar aktif saat ini.
- **Skia**: target graphics engine 2D native. Belum terintegrasi. Jangan menghapus GLES2 sebelum prototype Skia lulus ARM64/ARM32, lifecycle surface/context, parity visual/performa, packaging, dan pengujian perangkat.
- **FFmpeg**: target media pipeline untuk decode/encode audio-video, muxing, dan ekspor. Bukan renderer interaktif brush/vector. Audit codec, lisensi LGPL/GPL, ABI, dan ukuran aplikasi sebelum integrasi.
- **JavaScript**: bahasa scripting dan extension API resmi untuk tools, effects, automation, animation scripting, dan plugin.
- **HTML5 Canvas 2D-compatible API**: API drawing untuk ekstensi JavaScript; bukan browser/WebView dan bukan renderer kedua yang selalu aktif. Hanya subset yang terdokumentasi, diterjemahkan menjadi command tervalidasi di Rust.
- **SVG**: aset yang dapat diedit dan dianimasikan melalui timeline Animcraft. Jangan mengeksekusi script dari SVG impor.
- **Timeline Animcraft**: model playback/keyframe kanonis; impor SMIL/CSS dilakukan sebagai subset terukur.

## Status nyata pada commit dasar

### Sudah ada
- Tahap 0 dan Tahap 1 telah dilaporkan selesai berdasarkan build, integrasi, dan tes perangkat sebelumnya. Pemulihan EGL context loss alami belum diverifikasi terpisah.
- Workspace Android Kotlin/Compose dan Rust, JNI native library, GLES2 renderer.
- Raster RGBA8, layer stack, brush/eraser, compositing, global undo/redo.
- Editor awal dengan kanvas dokumen 2048×2048, palet, ukuran brush/eraser, preview brush, tambah/pilih/hapus/rename/reorder/visibility/opacity layer, zoom, Fit, dan pan/pinch.
- Kontrak renderer backend `RendererBackend` / `RendererBackendKind`.
- Kontrak Canvas command batch `Canvas2DCommand` / `Canvas2DBatch` dengan validasi dasar.
- Crate `animcraft-media` dengan `Rational`, `VideoFrame`, `VideoExportConfig`, dan trait `VideoEncoder`.
- Dokumentasi arsitektur dan roadmap.

### Belum ada / jangan diklaim tersedia
- Skia backend nyata atau migrasi renderer.
- FFmpeg adapter nyata, decode/encode video/audio, atau ekspor.
- JavaScript runtime terintegrasi; QuickJS-NG/rquickjs dan Boa masih kandidat evaluasi.
- Bridge JavaScript → Canvas commands → Rust document/layer/history/renderer.
- Penyimpanan/pembukaan proyek persisten.
- Timeline/frame-by-frame/onion skin/playback.
- SVG importer animasi yang editable.
- Pressure/tilt stylus, selection, fill, dan fitur produksi lain yang belum terhubung.

### CI pada commit dasar
Commit `2892e20a8574f289e10722ad77a81d90b727656b` memiliki hasil sukses:
- Rust CI: https://github.com/hafefrock/Animcraft/actions/runs/53134044978
- Android Native CI: https://github.com/hafefrock/Animcraft/actions/runs/53134044972
- Android APK Build: https://github.com/hafefrock/Animcraft/actions/runs/53134044939

CI hijau membuktikan pemeriksaan otomatis/build, bukan verifikasi semua perilaku pada perangkat fisik. Status penerimaan Tahap 2 masih memerlukan checklist perangkat di dokumen tahap 2.

## Urutan kerja yang disarankan

1. Verifikasi status branch, commit, workflow CI terbaru, dan APK artifact. Jangan mengandalkan status lama dari dokumen ini.
2. Selesaikan verifikasi perangkat Tahap 2. Beri pengguna instruksi pengujian APK hanya saat APK terbaru yang relevan siap; jelaskan tindakan uji dengan langkah sederhana.
3. Rancang dan implementasikan format proyek berversi serta save/load persisten (termasuk layer, pixel data, metadata, ukuran kanvas, dan validasi). Tentukan integrasi Android Storage Access Framework; uji round-trip, file rusak, versi lama/baru, dan kegagalan I/O.
4. Setelah model project stabil, rancang model timeline/frame-by-frame di Rust: frame rate/timebase, exposure, layer track, playback clock, onion-skin data, history/undo, dan tes deterministik. Jangan membuat UI timeline palsu sebelum core siap.
5. Sambungkan renderer abstraction dan evaluasi prototype Skia terpisah tanpa mematikan GLES2.
6. Buat prototype runtime JavaScript di Android ARM64/ARM32: bandingkan QuickJS-NG via rquickjs dan Boa dengan ukuran binary, conformance, startup, memori, interruption/time budget, dan permission boundary.
7. Sambungkan Canvas-compatible API subset ke command Rust, document/layer/history dan renderer.
8. Implementasikan FFmpeg adapter setelah frame renderer dan timeline export contract stabil; audit lisensi/codec/ABI.
9. Lanjutkan SVG editable/animation, efek, audio, 3D pendukung, dan UI lengkap sesuai roadmap.

Prioritas teknis boleh berubah jika bukti kode atau hasil tes menunjukkan blocker. Catat alasan dan update roadmap.

## Protokol setiap sesi

- Mulai dengan status GitHub aktual; jangan mengasumsikan commit ini masih HEAD.
- Periksa file dan API yang akan disentuh sebelum coding.
- Jangan mengubah JNI contract tanpa memeriksa kedua sisi dan tes simbol.
- Pertahankan ARM64 dan ARM32.
- Jalankan `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`, serta build/test Android yang relevan.
- Tunggu workflow GitHub Actions untuk commit terbaru selesai. Baca log jika gagal dan perbaiki penyebabnya.
- Bedakan: kode ditulis, tes lokal lulus, CI lulus, APK terbangun, dan uji perangkat lulus. Itu status yang berbeda.
- Setiap perubahan arsitektur dicatat dalam `docs/`, `ROADMAP.md`, dan panduan AI bila perlu.
- Laporan akhir sesi harus mencantumkan commit SHA, file berubah, tes yang benar-benar dijalankan, CI, APK/artifact bila ada, batasan, dan apakah pengguna perlu melakukan tes perangkat.
- Jangan pernah meminta pengguna mengubah Android Studio secara manual tanpa menjelaskan file/tindakan spesifik dan alasan.

## Aturan penting untuk AI Studio dan alat AI yang menghasilkan aplikasi

Animcraft **bukan** aplikasi React/web. Jangan membuat ulang Animcraft sebagai web app. Jika memakai Google AI Studio Build, pilih jalur Android native jika tersedia, tetapi tetap perlakukan repo Rust/Kotlin yang ada sebagai sumber kebenaran. Lihat `docs/GOOGLE_AI_STUDIO.md` untuk prosedur dan prompt aman. Jika AI Studio tidak dapat mempertahankan workspace Rust/NDK/JNI, gunakan AI Studio untuk analisis, review, desain, dan patch terarah; terapkan perubahan melalui GitHub/lingkungan Android yang mendukung seluruh toolchain.

## Prompt pembuka untuk AI penerus

"Baca `docs/AI_HANDOFF.md` dan semua dokumen yang dirujuk sebelum melakukan perubahan. Periksa repository `hafefrock/Animcraft`, branch `main`, commit dan GitHub Actions terkini. Jangan membuat ulang aplikasi atau mengganti arsitektur. Laporkan ringkasan status faktual dan satu langkah implementasi berikutnya yang paling aman. Setelah itu lanjutkan pekerjaan nyata secara bertahap, pertahankan Rust + Kotlin/Compose + JNI + GLES2 aktif, dan jangan mengklaim fitur Skia, FFmpeg, JavaScript runtime, save/load, atau timeline sudah tersedia jika belum terintegrasi dan diuji."
