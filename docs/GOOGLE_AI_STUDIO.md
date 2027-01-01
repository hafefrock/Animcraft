# Menggunakan Google AI Studio untuk Melanjutkan Animcraft

Tanggal: 2027-01-01  
Repository sumber: https://github.com/hafefrock/Animcraft  
Handoff utama: [AI_HANDOFF.md](AI_HANDOFF.md)

## Pahami batas platform

Google AI Studio Build menyediakan alur untuk membuat aplikasi web dan, pada dokumentasi saat ini, juga aplikasi Android native berbasis Kotlin + Jetpack Compose. Dokumentasi Google menjelaskan impor repository melalui **Build → Add files (+) → Import from GitHub**, serta sinkronisasi GitHub dua arah melalui **Settings → GitHub**. Lihat dokumentasi resmi: https://ai.google.dev/gemini-api/docs/aistudio-build-mode

Namun Animcraft bukan proyek Android Kotlin sederhana: ia adalah workspace multi-crate Rust + Android Gradle + JNI + NDK + GLES2. Belum ada bukti bahwa AI Studio Build dapat menjalankan seluruh toolchain Rust/NDK, mem-build kedua ABI, atau menjaga seluruh kontrak JNI. Karena itu:

- Gunakan repository yang sudah ada; jangan buat project baru sebagai pengganti.
- Jangan memilih web app/React untuk Animcraft.
- Jika tersedia pemilih platform, pilih Android native hanya untuk analisis/iterasi yang sesuai.
- Jangan menganggap preview browser/emulator AI Studio setara dengan build APK/NDK penuh atau pengujian perangkat.
- Jangan mengubah struktur workspace, plugin Gradle, Cargo workspace, JNI names, ABI, renderer, atau workflow CI secara massal.
- Jangan menyalin seluruh repo ke project AI Studio baru lalu menjadikannya repo utama.
- Pertahankan GitHub `hafefrock/Animcraft` sebagai sumber kebenaran tunggal.

## Cara memulai

1. Buka https://aistudio.google.com/ dan masuk ke Build.
2. Pilih **Add files (+) → Import from GitHub**, lalu pilih `hafefrock/Animcraft` jika repository tersedia untuk akun yang terhubung.
3. Sebelum meminta perubahan, berikan instruksi pembuka di bawah. Minta AI membaca `README.md`, `ROADMAP.md`, `CLAUDE.md`, dan `docs/AI_HANDOFF.md`.
4. Minta audit dan laporan terlebih dahulu; jangan langsung meminta redesign atau rewrite.
5. Pastikan branch dan commit yang sedang diedit benar. Periksa diff sebelum push/sync.
6. Hindari dua AI mengedit file yang sama secara bersamaan. Selesaikan satu perubahan, review diff, jalankan CI, baru lanjutkan.
7. Jika AI Studio tidak dapat memahami/build Rust workspace, jangan memaksa. Gunakan Claude atau lingkungan coding yang mendukung Rust + Android NDK untuk implementasi, sedangkan AI Studio dapat membantu review, desain, atau analisis yang tidak mengubah repo.

## Prompt pertama untuk Google AI Studio

Gunakan teks ini sebagai instruksi awal:

> Anda adalah engineer yang melanjutkan repository Animcraft yang sudah ada, bukan membuat aplikasi baru.
>
> Repository kanonis: https://github.com/hafefrock/Animcraft (branch main).
>
> Baca terlebih dahulu README.md, ROADMAP.md, CLAUDE.md, docs/AI_HANDOFF.md, docs/stage-2-raster-layers.md, docs/technology-evaluation-rendering-svg-media.md, dan docs/javascript-runtime-extension-architecture.md.
>
> Animcraft adalah editor animasi Android 2D-first dengan workspace Rust multi-crate, Kotlin + Jetpack Compose, JNI, Android NDK, dan GLES2. Rust adalah core otoritatif. GLES2 adalah renderer aktif. Skia adalah target yang belum terintegrasi. FFmpeg belum terintegrasi. JavaScript runtime belum dipilih/diintegrasikan. Canvas2D command contract dan media contract baru berupa fondasi, belum terhubung end-to-end.
>
> Jangan membuat aplikasi React/web. Jangan membuat repository baru. Jangan mengganti Rust dengan JavaScript/Kotlin. Jangan menghapus GLES2. Jangan menambahkan Skia, FFmpeg, atau JavaScript runtime tanpa prototype Android ARM64/ARM32 dan evaluasi lisensi/performa/ukuran. Jangan mengarang hasil tes.
>
> Tahap pertama hanya audit: periksa struktur repo, commit HEAD, workflow CI terbaru, file utama, kontrak JNI, Cargo workspace, dan Gradle/NDK setup. Laporkan apa yang benar-benar dapat Anda baca dan jalankan. Jangan mengubah file sebelum audit selesai.
>
> Setelah audit, usulkan satu tugas kecil berikutnya yang paling aman. Jika toolchain Rust/NDK tidak tersedia di lingkungan Anda, katakan dengan jelas dan jangan mengklaim build Android berhasil.

## Prompt lanjutan setelah audit

> Kerjakan hanya tugas berikut: [TULIS SATU TUGAS SPESIFIK].
>
> Sebelum mengedit, identifikasi file dan kontrak yang terpengaruh. Buat perubahan sekecil mungkin. Pertahankan kompatibilitas ARM64 dan ARM32 serta semua kontrak JNI. Tambahkan tes yang relevan. Jalankan hanya pemeriksaan yang benar-benar tersedia, dan laporkan perintah serta hasil aktual. Jangan mengklaim CI atau uji perangkat lulus jika belum dijalankan. Tampilkan ringkasan diff dan tunggu review sebelum perubahan besar berikutnya.

## Pengamanan sinkronisasi GitHub

AI Studio mendukung impor repository dan sinkronisasi dua arah menurut dokumentasi Google. Itu berarti perubahan yang dibuat di luar AI Studio dapat ditarik, dan perubahan dari AI Studio dapat didorong kembali.

Agar tidak kehilangan pekerjaan:

- Sebelum sesi, periksa commit HEAD di GitHub.
- Jangan biarkan Claude dan AI Studio mengedit branch `main` secara bersamaan.
- Lebih aman gunakan branch kerja terpisah untuk eksperimen AI Studio bila fitur branch tersedia.
- Review seluruh diff sebelum push; tolak file hasil generate yang tidak relevan, perubahan dependency tak diminta, atau penghapusan workflow.
- Jika ada konflik, jadikan versi GitHub yang sudah direview dan CI hijau sebagai dasar; jangan pilih "keep AI Studio" secara membabi buta.
- Setelah push, pastikan commit muncul di GitHub dan jalankan/cek seluruh workflow.
- Jangan pernah menempelkan API key, token GitHub, password, atau secret ke prompt atau file repo.

## Tugas yang cocok untuk AI Studio

- Membaca dan menjelaskan struktur kode.
- Review UI Compose dan memberi saran desain.
- Meninjau dokumentasi, roadmap, dan konsistensi instruksi.
- Membantu merancang mockup atau spesifikasi interaksi.
- Mengusulkan patch kecil yang dapat diperiksa.

## Tugas yang perlu lingkungan build Android/Rust lengkap

- Build Cargo workspace dan cross-compile Android ARM64/ARM32.
- Mengubah JNI Rust/Kotlin dan memverifikasi simbol native.
- Mengintegrasikan Skia, FFmpeg, atau JavaScript runtime.
- Menjalankan Gradle/NDK build penuh, mengukur ukuran APK, dan memeriksa native packaging.
- Menguji GLES2/Skia lifecycle, gesture, rendering, performa, dan behavior pada perangkat nyata.

## Referensi resmi

- Google AI Studio Build mode: https://ai.google.dev/gemini-api/docs/aistudio-build-mode
- Google AI Studio: https://aistudio.google.com/
