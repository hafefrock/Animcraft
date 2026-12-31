# Native Libraries (`jniLibs`)

Direktori ini disiapkan untuk hasil build **library Rust asli** (`crates/animcraft-android`):

- `arm64-v8a/libanimcraft_android.so` ← dari `target/aarch64-linux-android/release/libanimcraft_android.so`
- `armeabi-v7a/libanimcraft_android.so` ← dari `target/armv7-linux-androideabi/release/libanimcraft_android.so`

**Catatan Tahap 0.4:** Tidak ada file `.so` palsu yang ditaruh di sini. Integrasi JNI baru boleh dianggap tervalidasi setelah kedua library hasil kompilasi Rust asli disalin ke folder ABI masing-masing dan diuji pada perangkat/emulator Android.
