# Core Rust Tahap 12–16 (Menunggu Verifikasi GitHub Actions & Integrasi)

Dokumen ini mencatat fondasi core Rust murni `std` untuk **Tahap 12–14** serta cakupan kerja tersisa untuk **Tahap 15–16**.

> **Penting:** Sesuai `ROADMAP.md`, seluruh modul ini **belum** berstatus "selesai" sampai lulus CI Rust, dihubungkan ke adapter native/media/JS/JNI/UI, dan diverifikasi pada perangkat Android asli.

## Modul yang sudah ditulis

| Tahap | File | Isi utama | Status |
|---:|---|---|---|
| 12 | `crates/animcraft-core/src/audio.rs` | `AudioClip`, `WaveformPeak`, `extract_waveform_peaks`, `Viseme`, `LipSyncCue`, `LipSyncTrack`, unit test | Ditulis — menunggu Rust CI |
| 13 | `crates/animcraft-media/src/pipeline.rs` | `ExportSessionState`, `ExportSession<E: VideoEncoder>` (validasi status, dimensi, dan PTS monotonik), unit test | Ditulis — menunggu Rust CI |
| 14 | `crates/animcraft-core/src/scripting.rs` | `EXTENSION_API_VERSION`, `ExtensionPermission`, `ExtensionManifest`, `ScriptBudget`, `CapabilityPolicy`, unit test | Ditulis — menunggu Rust CI |

## Pekerjaan tersisa (Tahap 15–16 & integrasi nyata)

- **Integrasi native & media**: koneksi JNI untuk semua modul core (`project_format`, `timeline`, `keyframe`, `vector`, `rig`, `mesh`, `scene3d`, `compositor`, `effects`, `audio`, `scripting`), parser XML/SVG & glTF/GLB penuh, migrasi renderer Skia (jika lolos gerbang), integrasi FFmpeg dengan audit lisensi LGPL/GPL, serta evaluasi prototype engine JS (`QuickJS-NG` vs `Boa`).
- **Tahap 15 (UI editor lengkap)**: panel timeline, keyframe/curve editor, rigging, 3D scene gizmo, audio waveform, manajemen aset, dan UI extension deklaratif di Kotlin/Compose.
- **Tahap 16 (Optimasi & stabilisasi)**: profiling performa, uji kompatibilitas lintas perangkat Android, crash testing, audit keamanan plugin, dan persiapan rilis.
