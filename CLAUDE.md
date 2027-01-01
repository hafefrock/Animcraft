# Panduan AI Coding — Animcraft

Dokumen ini berlaku untuk Claude dan AI coding lain. Untuk instruksi handoff lengkap lintas-platform, baca [`docs/AI_HANDOFF.md`](docs/AI_HANDOFF.md). Untuk penggunaan Google AI Studio, baca [`docs/GOOGLE_AI_STUDIO.md`](docs/GOOGLE_AI_STUDIO.md).

## Identitas proyek
Animcraft adalah studio animasi Android **2D-first**. Repository utama: `hafefrock/Animcraft`, branch kerja: `main`.

## Arsitektur yang wajib dipertahankan
- Rust adalah core otoritatif untuk dokumen, gambar, layer, history, rendering, dan operasi berat.
- Kotlin + Jetpack Compose menangani UI dan integrasi platform Android.
- JNI adalah batas eksplisit antara Kotlin dan Rust. Jaga nama package, signature, simbol, tipe data, dan aturan thread tetap sinkron.
- Target graphics engine 2D native adalah Skia. Renderer aktif saat ini tetap GLES2; jangan mengganti atau menghapus jalurnya sebelum prototype Skia lulus evaluasi, build ARM64/ARM32, surface lifecycle, visual/performance parity, packaging, dan tes perangkat.
- FFmpeg adalah target media pipeline untuk decode/encode video/audio, muxing, dan ekspor; bukan renderer interaktif brush/vector. Audit konfigurasi dan lisensi sebelum menambahkan dependency.
- HTML5 Canvas 2D-compatible API disediakan untuk ekstensi JavaScript sebagai API drawing, bukan browser/WebView atau renderer kedua yang selalu aktif. Adapter menerjemahkan Canvas calls menjadi command/path tervalidasi di Rust agar terhubung ke layer, history, dan renderer backend.
- JavaScript direncanakan sebagai scripting/extension layer melalui API host terversi termasuk Canvas 2D-compatible drawing API; jangan memindahkan core atau render loop ke JavaScript.
- SVG direncanakan sebagai aset yang dapat diedit dan dianimasikan melalui timeline Animcraft.

## Status saat handoff
- Tahap 0 dan Tahap 1: dinyatakan selesai sesuai catatan proyek dan verifikasi perangkat yang telah dilaporkan; pemulihan EGL context loss alami masih belum diuji secara terpisah.
- Tahap 2: core raster, layer, brush/eraser, compositing, undo/redo, JNI, dan workspace editor awal sudah diimplementasikan. Kanvas editor berukuran dokumen 2048×2048, memiliki zoom, Fit, serta Hand pan/pinch.
- Commit terakhir saat panduan ini ditulis: lihat riwayat GitHub branch `main`. Jangan mengasumsikan perubahan lokal yang belum di-commit.
- Tahap 2 belum boleh ditandai selesai sampai build terbaru hijau dan interaksi editor terbaru diverifikasi di perangkat Android: gambar, hapus, undo/redo, tambah dan ganti layer aktif, zoom, pan, Fit, serta orientasi layar.
- Timeline masih placeholder tahap berikutnya; jangan menyatakan animasi frame-by-frame sudah tersedia.
- Penyimpanan proyek persisten, ekspor, pressure/tilt stylus, selection, dan fill belum menjadi fitur editor produksi.

## Aturan kerja
1. Sebelum mengubah file, baca implementasi dan kontrak terkait. Jangan menebak API JNI.
2. Buat perubahan kecil, koheren, dan teruji. Hindari refactor besar yang tidak diperlukan.
3. Jangan membuat tombol atau panel yang tampak aktif tetapi belum memiliki implementasi nyata. Jika belum ada, tampilkan sebagai belum tersedia atau catat di roadmap.
4. Pertahankan kompatibilitas ARM64 dan ARM32 bila menyentuh native build.
5. Jalankan pemeriksaan relevan dan tunggu semua GitHub Actions pada commit terbaru selesai. Perbaiki kegagalan berdasarkan log, bukan asumsi.
6. Jangan menyatakan tahap selesai hanya karena commit atau CI hijau. Verifikasi perangkat tetap diperlukan untuk Surface, gesture, rendering, lifecycle, dan perilaku UI.
7. Setiap keputusan arsitektur, batasan, dan langkah berikutnya harus dicatat di `docs/` dan `ROADMAP.md`.
8. Jangan mengubah workflow CI, dependency native, atau pilihan backend tanpa alasan teknis dan catatan evaluasi.

## Pemeriksaan standar
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
./gradlew :app:assembleDebug :app:testDebugUnitTest
```

## Prioritas terdekat
Selesaikan validasi Tahap 2. Setelah gerbang perangkat lulus, lanjutkan Tahap 3: model timeline/frame-by-frame, exposure, onion skin, playback clock, dan tes core terlebih dahulu. Jangan mulai dengan membuat UI timeline palsu. Desain dan implementasi UI dilakukan setelah model dan kontraknya jelas.

## Aturan handoff lintas-AI
- Repository `hafefrock/Animcraft` pada GitHub adalah sumber kebenaran tunggal.
- Jangan membuat ulang proyek sebagai React/web app atau mengganti stack Rust + Kotlin/Compose + JNI.
- Jangan mengedit `main` secara bersamaan dari beberapa AI. Periksa commit HEAD dan diff sebelum sinkronisasi.
- Jika lingkungan AI tidak mendukung Rust/NDK/JNI build penuh, batasi pekerjaan pada audit/review atau patch terarah dan nyatakan keterbatasan toolchain.
- Untuk prosedur Google AI Studio, ikuti `docs/GOOGLE_AI_STUDIO.md`.

## Cara melaporkan progres
Untuk setiap sesi, laporkan commit SHA, file yang diubah, tes yang benar-benar dijalankan, hasil CI, artifact APK jika tersedia, keterbatasan, dan tindakan yang masih harus dilakukan pengguna. Jangan mengklaim akses perangkat atau verifikasi yang tidak dilakukan.
