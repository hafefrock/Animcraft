//! Batas library native Android untuk Animcraft.
//!
//! Crate ini menyediakan library `cdylib` dan satu titik masuk JNI awal.
//! Nama simbol JNI mengikuti kontrak paket Kotlin `com.animcraft.app`.

use jni::objects::JObject;
use jni::sys::jint;
use jni::JNIEnv;

/// Mengembalikan versi format proyek yang didukung oleh core Animcraft.
fn project_format_version() -> jint {
    animcraft_core::PROJECT_FORMAT_VERSION as jint
}

/// Titik masuk JNI untuk
/// `com.animcraft.app.NativeBridge.nativeProjectFormatVersion()`.
///
/// Parameter objek adalah receiver dari metode native instance Kotlin.
#[allow(non_snake_case)]
#[no_mangle]
pub extern "system" fn Java_com_animcraft_app_NativeBridge_nativeProjectFormatVersion(
    _env: JNIEnv<'_>,
    _this: JObject<'_>,
) -> jint {
    project_format_version()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_mengembalikan_versi_format_dari_core() {
        assert_eq!(project_format_version(), 1);
    }
}
