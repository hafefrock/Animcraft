# Roadmap Animcraft

Dokumen ini adalah urutan resmi pengembangan. Pekerjaan dilakukan berurutan; tahap berikutnya tidak dimulai sebelum kriteria tahap aktif terpenuhi atau pengecualian teknis dicatat.

## Prinsip produk

Animcraft adalah studio animasi Android dengan pendekatan **2D-first**. Konten karakter, gambar, rig, timeline, dan komposisi utama adalah 2D. Fitur 3D berperan sebagai latar, objek, kamera, dan lingkungan pendukung produksi 2D.

## Status pengerjaan

- Tahap 0: selesai; integrasi JNI Rust telah dijalankan dan mengembalikan format proyek v1 pada perangkat Android.
- Tahap 1: sedang berjalan. Subtahap 1.1 menyiapkan kontrak GPU backend-neutral dan pembentukan draw-list 2D. Backend Android dan presentasi GPU belum tersedia.
- Tahap 2 dan seterusnya: belum dimulai.

## Tahapan

| Tahap | Nama | Kriteria utama |
|---:|---|---|
| 0 | Fondasi proyek dan integrasi Android | Struktur repo, workspace Rust, kerangka Android, CI dasar, dan dokumentasi build tervalidasi |
| 1 | Abstraksi GPU dan renderer 2D | Inisialisasi GPU, surface Android, pipeline 2D, dan uji render dasar |
| 2 | Gambar raster dan sistem layer | Kanvas raster, brush dasar, layer, undo/redo |
| 3 | Timeline dan frame-by-frame | Timeline, frame, exposure sheet, onion skin |
| 4 | Keyframe dan tween | Keyframe, interpolasi, easing, playback |
| 5 | Renderer vektor | Path, stroke, fill, transformasi |
| 6 | Bone rigging dan IK | Skeleton 2D, parent bone, inverse kinematics |
| 7 | Deformasi mesh | Mesh karakter, weight, deformasi |
| 8 | Renderer 3D | Import glTF/GLB, mesh, material, depth |
| 9 | Kamera dan lingkungan 3D | Kamera, transformasi scene, pencahayaan pendukung |
| 10 | Kompositor hybrid | Penggabungan layer 2D dan scene 3D |
| 11 | Efek visual | Efek 2D dan compositing nodes |
| 12 | Audio dan lip-sync | Audio timeline, waveform, sinkronisasi mulut |
| 13 | Ekspor video | Render frame, encoding Android, ekspor video |
| 14 | UI editor lengkap | Workspace editor, panel, tool, timeline, manajemen aset |
| 15 | Optimasi dan stabilisasi | Kinerja, kompatibilitas perangkat, crash testing, rilis |

## Definisi selesai

Setiap tahap harus memiliki:
1. Implementasi sesuai ruang lingkup tahap.
2. Pengujian otomatis yang relevan.
3. Pemeriksaan GitHub Actions yang berhasil.
4. Catatan keterbatasan dan keputusan teknis.
5. Verifikasi manual pada Android ketika tahap menyentuh perangkat atau GPU.

Status tidak boleh ditandai selesai hanya karena kode sudah di-commit.
