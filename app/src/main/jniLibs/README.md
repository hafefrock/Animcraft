# Native Libraries (`jniLibs`)

Direktori ini disiapkan untuk hasil build **library Rust asli** (`crates/animcraft-android`):

- `arm64-v8a/libanimcraft_android.so` ← dari target Rust `aarch64-linux-android`
- `armeabi-v7a/libanimcraft_android.so` ← dari target Rust `armv7-linux-androideabi`

## Mengambil hasil build dari GitHub Actions

Workflow **Android Native CI** mengunggah dua artifact terpisah setelah kompilasi berhasil:

- `animcraft-native-aarch64-linux-android`
- `animcraft-native-armv7-linux-androideabi`

Unduh artifact dari halaman run Android Native CI, ekstrak masing-masing, lalu salin file `libanimcraft_android.so` ke folder ABI yang sesuai di bawah `app/src/main/jniLibs/`.

| ABI Android | Target Rust | Lokasi file |
|---|---|---|
| `arm64-v8a` | `aarch64-linux-android` | `app/src/main/jniLibs/arm64-v8a/libanimcraft_android.so` |
| `armeabi-v7a` | `armv7-linux-androideabi` | `app/src/main/jniLibs/armeabi-v7a/libanimcraft_android.so` |

Setelah menyalin library, bangun ulang APK dan uji pemanggilan `NativeBridge.nativeProjectFormatVersion()` pada perangkat/emulator dengan ABI yang sesuai. Hasil CI hanya membuktikan kompilasi silang berhasil; belum membuktikan pemuatan library atau pemanggilan JNI saat aplikasi berjalan.

**Catatan:** Jangan membuat file `.so` pengganti atau palsu. Status integrasi JNI baru dapat dinyatakan tervalidasi setelah kedua library asli diuji pada Android.
