# Tahap 1 — GPU Abstraction dan Renderer 2D

## Subtahap 1.1 — Kontrak GPU dan geometri 2D backend-neutral

Status: implementasi awal; belum menandai Tahap 1 selesai.

### Yang ditambahkan
- Crate Rust baru `animcraft-renderer`, terpisah dari core aplikasi dan JNI.
- Kontrak GPU bersama: jenis backend Vulkan/OpenGL ES, format surface, konfigurasi ukuran surface, kapabilitas, dan trait `GpuBackend`.
- Validasi dimensi surface agar ukuran nol ditolak.
- Renderer 2D awal yang mengubah rectangle pixel-space (origin kiri-atas) menjadi empat vertex NDC dan enam indeks (dua segitiga).
- Tes unit untuk konfigurasi surface, validasi viewport/geometri, serta hasil konversi koordinat.

### Batasan yang diketahui
- Belum ada implementasi backend Vulkan atau OpenGL ES.
- Belum ada koneksi Android `Surface`/ANativeWindow ke renderer.
- Belum ada shader, pipeline GPU, swapchain, atau presentasi frame ke layar.
- Karena itu, kode ini baru kontrak dan pembentukan draw-list; belum membuktikan pixel tampil di perangkat.

### Kriteria subtahap berikutnya
1. Pilih jalur backend Android dengan fallback yang terdefinisi.
2. Implementasikan lifecycle surface Android dan resize.
3. Implementasikan pipeline GPU untuk draw-list 2D.
4. Tambahkan pengujian integrasi dan verifikasi render pada perangkat Android.

## Validasi
Jalankan:
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
