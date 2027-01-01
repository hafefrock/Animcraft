# Spesifikasi Format Proyek Persisten Animcraft (Rancangan & Draf Codec v1)

**Status:** Modul Rust awal (`crates/animcraft-core/src/project_format.rs`) telah ditulis sebagai format biner `ACFTPROJ` v1 (bebas dependency eksternal, CRC-32 IEEE, batas ukuran/dimensi/alokasi fallible). **Belum diverifikasi `cargo fmt`/`clippy`/`test` di lingkungan ini** (menunggu GitHub Actions CI) dan **belum terhubung ke JNI / Android SAF**.  
**Referensi:** `docs/AI_HANDOFF.md` (langkah kerja #3), `crates/animcraft-core/src/lib.rs`, `crates/animcraft-core/src/raster.rs`, `crates/animcraft-core/src/document.rs`.

## Tujuan

Menyediakan penyimpanan/pembukaan proyek yang:
1. Berversi eksplisit (`PROJECT_FORMAT_VERSION` saat ini `1`).
2. Aman terhadap file rusak, dimensi berlebihan, overflow ukuran, dan kegagalan alokasi.
3. Tidak bergantung pada alamat pointer atau detail memori Rust.
4. Dapat dibaca/ditulis melalui Android Storage Access Framework (SAF) tanpa meminta izin penyimpanan luas (`READ_EXTERNAL_STORAGE` / `READ_MEDIA_*`).

## Tipe core Rust yang harus dipetakan

| Tipe `animcraft-core` | Catatan serialisasi |
|---|---|
| `PROJECT_FORMAT_VERSION` (`u32`) | Wajib ditulis pada header manifest sebagai `format_version`. |
| `ProjectInfo` | `name`, `frames_per_second`, `width`, `height` (validasi sama dengan `ProjectInfo::new`). |
| `LayerStack` | Ukuran kanvas (`width`, `height`) dan urutan layer bottom-to-top (`0` = terbawah). |
| `RasterLayer` | `id` (`LayerId::get()` non-nol dan unik), `name`, `visible`, `opacity` (`0..=255`). |
| `RasterImage` | `width`, `height`, piksel RGBA8 non-premultiplied (`width * height * 4` byte, baris atas-ke-bawah). |
| `ProjectHistory` | Tidak disimpan secara default pada v1 (menghemat ukuran file; dicatat sebagai opsi masa depan). |

## Struktur paket `.animcraft` (usulan v1)

Kontainer ZIP tidak terenkripsi atau arsip terstruktur sederhana:

```text
project.animcraft (ZIP)
├── manifest.json         # metadata versi, ProjectInfo, daftar layer & checksum
└── layers/
    ├── layer_<id>.rgba   # atau PNG lossless tervalidasi untuk ukuran kecil
    └── ...
```

### Field minimum `manifest.json`

- `magic`: `"animcraft-project"`
- `format_version`: integer (`1`)
- `project`: `{ name, frames_per_second, width, height }`
- `canvas`: `{ width, height, color_format: "rgba8" }`
- `layers`: array terurut dari bawah ke atas:
  - `id`: integer positif unik (u64, dikirim sebagai string JSON untuk mencegah kehilangan presisi JS/parser)
  - `name`: string (maksimal karakter terkendali, non-kosong setelah trim atau fallback eksplisit)
  - `visible`: boolean
  - `opacity`: integer `0..=255`
  - `pixel_file`: path relatif dalam arsip (wajib dicegah path traversal `..` atau path absolut)
  - `encoding`: `"rgba8-raw"` atau `"png-rgba8"`
  - `uncompressed_bytes`: u64
  - `checksum_sha256`: string hex lowercase

## Aturan validasi wajib saat memuat

1. **Versi**: tolak jika `format_version == 0` atau lebih baru dari versi yang didukung dengan error terstruktur (`UnsupportedVersion`).
2. **Path traversal**: tolak semua entri arsip yang mengandung `..`, `/` awal, `\`, atau symlink.
3. **Batas ukuran**:
   - Terapkan batas dimensi kanvas dan total byte terdekompresi sebelum alokasi (`zip bomb` guard).
   - Gunakan reservasi fallible (`RasterImageError::AllocationFailed`).
4. **Konsistensi layer**:
   - Semua `LayerId` wajib > 0 dan unik.
   - Dimensi tiap layer wajib cocok dengan dimensi kanvas.
   - Panjang byte piksel wajib cocok dengan `checked_mul(width, height, 4)`.
   - Verifikasi `checksum_sha256` sebelum menerima data piksel.
5. **Atomisitas**:
   - Saat **save** via SAF: tulis ke file sementara atau stream yang dipastikan selesai + flush sebelum menandai tersimpan. Jangan menimpa proyek lama jika serialisasi gagal di tengah.
   - Saat **load**: bangun `RasterDocument` baru di memori; baru ganti dokumen aktif setelah seluruh layer valid.

## Batas Kotlin ↔ Rust (draf — jangan ditambahkan sebelum Rust siap)

- Kotlin menangani `ActivityResultContracts.CreateDocument` / `OpenDocument` (SAF) dan menampilkan status I/O/error kepada pengguna.
- Rust bertanggung jawab penuh pada serialisasi, validasi, checksum, dan konstruksi `RasterDocument`.
- Opsi jembatan data:
  - Passing path file privat cache aplikasi (`context.cacheDir`) atau file descriptor (`dup`/owned fd dari `ParcelFileDescriptor.detachFd()` dengan kontrak kepemilikan eksplisit) agar tidak menyalin seluruh buffer RGBA8 ganda di heap JVM.

## Matriks pengujian wajib saat implementasi

1. **Round-trip**: proyek 1 layer, multi-layer, layer tersembunyi, opacity parsial, nama Unicode.
2. **File rusak**: JSON invalid, magic salah, checksum tidak cocok, file piksel hilang, panjang buffer tidak cocok.
3. **Keamanan**: entri ZIP dengan `../`, dimensi nol, dimensi overflow, zip bomb (rasio dekompresi melebihi batas).
4. **Kompatibilitas versi**: `format_version = 0` dan `format_version = 999` ditolak secara bersih tanpa crash.
5. **Kegagalan I/O Android**: izin dibatalkan pengguna, penyimpanan penuh, proses dihentikan saat save/load.
6. **Performa & ABI**: uji memori pada kanvas `2048×2048` di perangkat ARM64 dan ARM32.
