# Native Libraries (`jniLibs`)

Library native Rust untuk Android dihasilkan otomatis oleh workflow **Android Native CI**.

| ABI Android | Target Rust | File |
|---|---|---|
| `arm64-v8a` | `aarch64-linux-android` | `arm64-v8a/libanimcraft_android.so` |
| `armeabi-v7a` | `armv7-linux-androideabi` | `armeabi-v7a/libanimcraft_android.so` |

## Alur otomatis

1. GitHub Actions mengompilasi crate `animcraft-android` untuk ARM64 dan ARM32.
2. Kedua hasil kompilasi diunggah sebagai artifact internal workflow.
3. Job `publish-native` mengunduh artifact, memvalidasi file, lalu menempatkannya ke folder ABI yang sesuai.
4. Jika ada perubahan, GitHub Actions membuat commit otomatis dengan pesan `build(android): publish native Rust libraries`.

Commit otomatis hanya mengubah folder `app/src/main/jniLibs/**`, yang dikecualikan dari pemicu push workflow ini agar tidak membuat loop CI.

## Validasi

Keberadaan file di repo dan keberhasilan kompilasi belum membuktikan JNI berjalan di perangkat. Setelah library masuk ke APK, pemanggilan `NativeBridge.nativeProjectFormatVersion()` tetap harus diuji pada Android/emulator dengan ABI yang sesuai.

Jangan mengganti library hasil build dengan file placeholder atau palsu.
