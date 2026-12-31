# Tahap 1 — GPU Abstraction dan Renderer 2D

## Subtahap 1.1 — Kontrak GPU dan geometri 2D backend-neutral

Status: implementasi awal dan pengujian otomatis tersedia; belum menandai Tahap 1 selesai.

### Yang tersedia
- Crate Rust `animcraft-renderer`, terpisah dari core dan JNI.
- Kontrak GPU: Vulkan/OpenGL ES, format surface, ukuran surface, kapabilitas, dan trait `GpuBackend`.
- Kebijakan pemilihan backend: mode otomatis memprioritaskan Vulkan dan fallback ke OpenGL ES; preferensi eksplisit tidak melakukan fallback diam-diam.
- Pemeriksaan kapabilitas minimum untuk pipeline 2D: surface presentation, indexed draw, dan batas tekstur nonzero.
- Renderer 2D awal yang mengubah rectangle pixel-space (origin kiri-atas) menjadi empat vertex NDC dan enam indeks.

### Batasan
- Belum ada adapter GPU Vulkan atau OpenGL ES yang membuat device/context nyata.
- Belum ada koneksi Android `Surface`/ANativeWindow, lifecycle surface, shader, pipeline GPU, swapchain, atau presentasi frame.
- Pemilihan backend saat ini hanya mengolah kapabilitas yang dilaporkan adapter; belum mendeteksi GPU perangkat secara langsung.

## Kriteria implementasi GPU berikutnya
1. Tambahkan adapter Android yang dapat membuat dan melaporkan kapabilitas backend nyata.
2. Hubungkan lifecycle surface Android dan resize.
3. Buat pipeline GPU untuk draw-list 2D.
4. Tangani surface loss, pause/resume, dan perangkat tanpa dukungan.
5. Verifikasi frame benar-benar tampil di perangkat Android.

## Validasi
```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
```
