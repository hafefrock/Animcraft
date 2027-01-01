# Core Rust Tahap 4–7 (Menunggu Verifikasi GitHub Actions)

Dokumen ini mencatat modul murni `std` Rust yang sudah ditulis di `crates/animcraft-core/src/` agar siap diverifikasi oleh GitHub Actions (`rust-ci.yml` dan `full-verify.yml`).

> **Penting:** Sesuai `ROADMAP.md`, modul-modul ini **belum** berstatus "selesai" sampai lulus CI Rust, dihubungkan ke renderer/JNI/UI, dan diuji pada perangkat Android yang relevan. Lingkungan Google AI Studio tidak memiliki toolchain `cargo` maupun Android NDK.

## Modul yang sudah ditulis

| Tahap | File | Isi utama | Status |
|---:|---|---|---|
| 4 | `crates/animcraft-core/src/keyframe.rs` | `KeyframeId`, `Easing` (`Linear`, `Hold`, `EaseIn`, `EaseOut`, `EaseInOut`, `CubicBezier` + solver Newton/bisection), `AnimationTrack`, `Transform2D`, `TransformTrackSet`, unit test | Ditulis — menunggu Rust CI |
| 5 | `crates/animcraft-core/src/vector.rs` | `Point2D`, `Rect2D`, `PathCommand`, `StrokeStyle`, `VectorPath` + `control_bounds()`, `VectorNode`, `VectorDocument` (cegah siklus hierarki), `CompatibilityReport`, `UnsupportedFeature`, unit test | Ditulis — menunggu Rust CI |
| 6 | `crates/animcraft-core/src/rig.rs` | `BoneId`, `AngleLimits`, `Bone`, `WorldBonePose`, `Skeleton2D` (`forward_kinematics`, `rest_poses`), `solve_two_bone_ik` analitik dengan clamp deterministik, unit test | Ditulis — menunggu Rust CI |
| 7 | `crates/animcraft-core/src/mesh.rs` | `MAX_INFLUENCES_PER_VERTEX`, `BoneWeight`, `MeshVertex`, `BoneSkinMatrix::from_rest_and_pose`, `DeformableMesh` (validasi indeks + normalisasi bobot + Linear Blend Skinning), unit test | Ditulis — menunggu Rust CI |

## Yang belum dikerjakan (tidak diklaim selesai)

- Pemetaan JNI dan UI Android untuk `project_format.rs`, `timeline.rs`, `keyframe.rs`, `vector.rs`, `rig.rs`, dan `mesh.rs`.
- Parser XML/SVG/SMIL/CSS (Tahap 5 penuh) dan rasterisasi/rendering vektor via Skia atau backend GPU.
- Tahap 8–16 (renderer 3D glTF/GLB, kamera 3D, kompositor hybrid, node efek, audio/lip-sync, FFmpeg export, JavaScript runtime, UI editor lengkap, optimasi/stabilisasi).
