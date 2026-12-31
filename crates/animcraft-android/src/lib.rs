//! Batas library native Android untuk Animcraft.
//!
//! Crate ini dikompilasi sebagai `cdylib` agar dapat menghasilkan library
//! native yang dapat dimuat oleh Android. Antarmuka JNI akan ditambahkan pada
//! subtahap 0.2.2; konfigurasi target Android/NDK berada pada subtahap 0.3.

/// Mengembalikan versi format proyek yang didukung oleh core Animcraft.
///
/// Fungsi ini menjadi pemeriksaan dependensi sederhana antara bridge Android
/// dan crate core. Fungsi JNI publik belum diekspos pada subtahap ini.
pub fn project_format_version() -> u32 {
    animcraft_core::PROJECT_FORMAT_VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bridge_menggunakan_versi_format_dari_core() {
        assert_eq!(project_format_version(), 1);
    }
}
