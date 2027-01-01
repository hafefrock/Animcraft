# Spesifikasi Tahap 3 — Timeline dan Frame-by-Frame (Rancangan & Core Awal)

**Status:** Modul Rust awal (`crates/animcraft-core/src/timeline.rs`) telah ditulis (`RationalRate`, `TrackId`, `CelId`, `FrameIndex`, `ExposureRange`, `TimelineCel`, `TimelineTrack`, `OnionSkinConfig`, `evaluate_onion_skin`, `PlaybackClock`, `Timeline`). **Belum diverifikasi `cargo fmt`/`clippy`/`test` di lingkungan ini** (menunggu GitHub Actions CI), **belum dihubungkan ke `ProjectHistory`/JNI/UI Android**, dan gerbang perangkat Tahap 2 tetap **tertunda**.  
**Prasyarat sebelum UI/JNI:**
1. Gerbang verifikasi perangkat Tahap 2 pada `docs/stage-2-raster-layers.md` telah lulus.
2. Modul core Rust lulus `cargo fmt`, `cargo clippy -- -D warnings`, dan `cargo test` di CI; **jangan** membuat UI timeline palsu di Kotlin sebelum kontrak JNI selesai (`CLAUDE.md`).

**Referensi:** `ROADMAP.md` (Tahap 3), `docs/AI_HANDOFF.md` (langkah kerja #4), `crates/animcraft-media/src/lib.rs` (`Rational`).

## Ruang lingkup Tahap 3

- Model timeline dan frame-by-frame deterministik di Rust.
- Exposure sheet (durasi tahan / *hold* per cel gambar).
- Konfigurasi dan data kompositing *onion skin* (frame sebelum/sesudah).
- Playback clock deterministik berbasis timebase rasional (tanpa thread tidur acak di core).
- Integrasi perubahan timeline ke `ProjectHistory` (global undo/redo bersama stroke dan layer).

### Di luar ruang lingkup Tahap 3 (Tahap selanjutnya)

- Keyframe, interpolasi, dan easing (Tahap 4).
- Vector / SVG animation importer (Tahap 5).
- Audio track dan lip-sync (Tahap 12).
- Encoding/ekspor video FFmpeg (Tahap 13).

## Model data usulan (Rust `animcraft-core`)

### 1. Identitas & waktu
- `TrackId(u64)`: ID opaque non-nol, monotonik (sama seperti pola `LayerId`).
- `CelId(u64)`: ID opaque non-nol menunjuk ke satu `LayerStack` / konten gambar raster.
- `FrameIndex(u32)`: indeks frame berbasis 0 (`0..total_frames`).
- `FrameRate` / timebase: gunakan rasional `numerator / denominator` (selaras dengan `animcraft_media::Rational`, misalnya `24/1`, `12/1`, `30000/1001`).

### 2. Exposure & Track
- `ExposureRange`:
  - `start_frame: FrameIndex`
  - `duration_frames: u32` (wajib `>= 1`)
  - Helper: `end_frame_exclusive()`, `contains(frame: FrameIndex)`.
- `TimelineCel`:
  - `id: CelId`
  - `range: ExposureRange`
  - `content`: referensi ke gambar/layer stack yang dapat digunakan ulang (*exposure hold* atau *instance*).
- `TimelineTrack`:
  - `id: TrackId`
  - `name: String`
  - `visible: bool`
  - `locked: bool`
  - `opacity: u8` (`0..=255`)
  - `cels: Vec<TimelineCel>` (invarian: terurut, tidak saling tumpang tindih pada frame yang sama).

### 3. Onion Skin
- `OnionSkinConfig`:
  - `enabled: bool`
  - `prev_frames: u8` (mis. `0..=5`)
  - `next_frames: u8` (mis. `0..=5`)
  - `prev_tint: Rgba8` (opsional, misalnya nuansa merah/oranye)
  - `next_tint: Rgba8` (opsional, misalnya nuansa biru/hijau)
  - `base_opacity: u8` (decay per jarak frame ditentukan fungsi murni deterministik).
- Output evaluator: daftar `OnionSkinSample { frame, direction, opacity, tint }` untuk dikompositkan di renderer aktif (GLES2 saat ini, Skia di masa depan).

### 4. Playback Clock
- `PlaybackState`: `Stopped`, `Playing`, `Paused`.
- `LoopMode`: `Once`, `Loop`.
- Fungsi deterministik: `advance(delta_us: u64)` menghitung `FrameIndex` saat ini tanpa overflow (gunakan `u128` untuk aritmetika antara `delta_us`, `numerator`, dan `denominator`).
- Core tidak menjalankan timer OS; Android (`Choreographer` / `withFrameNanos`) memberi delta waktu aktual ke controller.

### 5. Integrasi Undo/Redo (`ProjectHistory`)
Tambahkan varian command terpisah agar urutan undo/redo tetap satu garis waktu global:
- `TimelineCommand::AddTrack`, `RemoveTrack`, `ReorderTrack`, `SetTrackVisibility`, `SetTrackOpacity`
- `TimelineCommand::InsertCel`, `RemoveCel`, `MoveCel`, `ResizeExposure`, `SplitCel`, `DuplicateCel`
- `TimelineCommand::SetFrameRate`, `SetTimelineLength`

## Kontrak JNI (draf untuk evaluasi setelah core stabil)

Semua operasi render tetap wajib berjalan pada thread pemilik GLES2/Skia; operasi CPU timeline diserialisasi oleh registry dokumen:
- Pembuatan/status: `getFrameCount`, `getCurrentFrame`, `setCurrentFrame`, `getFpsRational`
- Track: `addTrack`, `removeTrack`, `moveTrack`, `setTrackVisibility`, `setTrackOpacity`
- Cel/exposure: `insertBlankCel`, `removeCel`, `setCelDuration`, `duplicateCel`
- Onion skin: `setOnionSkinConfig`
- Render: `nativeRasterRenderFrame(documentHandle, surfaceHandle, frameIndex, ...)` (mempertahankan `nativeRasterRender` lama sampai migrasi selesai)

## Batas UI Android (setelah core & JNI lulus)

- Panel timeline di `EditorScreen.kt` tetap **collapsible** agar kanvas maksimal di ponsel potret (sesuai `docs/editor-ui-design-direction.md`).
- Hanya tampilkan kontrol yang benar-benar sudah terhubung ke Rust/JNI.
- Sediakan tombol Play/Pause, step prev/next frame, indikator `frame / total`, toggle onion skin, serta sel exposure yang memenuhi target sentuh minimal `48.dp`.

## Pengujian deterministik wajib (Rust & JVM)

1. Invarian non-overlap `TimelineCel` saat insert/move/resize/split.
2. Perhitungan `PlaybackClock::advance` untuk `24/1`, `12/1`, `30/1`, dan `30000/1001` pada delta besar/kecil (tanpa drift kumulatif atau overflow).
3. Mode `Once` berhenti tepat di frame terakhir; mode `Loop` kembali ke frame 0.
4. Undo/redo campuran antara stroke gambar, perubahan layer, dan perubahan cel/exposure dalam satu `ProjectHistory`.
5. Perhitungan opacity/arah `OnionSkinConfig` di batas awal (frame 0) dan akhir timeline.
6. Verifikasi packaging dan lifecycle `Choreographer`/pause/resume di perangkat fisik ARM64 dan ARM32.
