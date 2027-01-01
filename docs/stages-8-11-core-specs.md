# Core Rust Tahap 8–11 (Menunggu Verifikasi GitHub Actions)

Dokumen ini mencatat modul murni `std` Rust untuk **Tahap 8–11** di `crates/animcraft-core/src/` agar siap diverifikasi oleh GitHub Actions (`rust-ci.yml`).

> **Penting:** Sesuai `ROADMAP.md`, modul-modul ini **belum** berstatus "selesai" sampai lulus CI Rust, dihubungkan ke renderer GPU/Skia/JNI/UI, dan diuji pada perangkat Android yang relevan.

## Modul yang sudah ditulis

| Tahap | File | Isi utama | Status |
|---:|---|---|---|
| 8–9 | `crates/animcraft-core/src/scene3d.rs` | `Vec3`, `Mat4` (`perspective`, `look_at_rh`), validator header `.glb` (`parse_glb_header`), `Material3D`, `Mesh3D`, `Camera3D`, `Light3D`, `Scene3D`, unit test | Ditulis — menunggu Rust CI |
| 10 | `crates/animcraft-core/src/compositor.rs` | `BlendMode` (`Normal`, `Multiply`, `Screen`, `Add`, `Darken`, `Lighten`), `CompositorPassKind`, `HybridCompositor`, `blend_pixel`, `composite_buffers`, unit test | Ditulis — menunggu Rust CI |
| 11 | `crates/animcraft-core/src/effects.rs` | `EffectKind` (`Brightness`, `Contrast`, `Grayscale`, `Invert`, `Tint`, `BoxBlur`), `EffectGraph` (DAG anti-siklus + urutan topologis), `apply_effect`, unit test | Ditulis — menunggu Rust CI |

## Yang belum dikerjakan (tidak diklaim selesai)

- Parser glTF/GLB penuh (JSON/buffer/tekstur), rasterizer/renderer 3D GPU, dan depth buffer.
- Pemetaan JNI dan UI Android untuk `scene3d.rs`, `compositor.rs`, dan `effects.rs`.
- Tahap 12–16 (audio & lip-sync, ekspor video FFmpeg, runtime JavaScript, UI editor lengkap, optimasi/stabilisasi).
