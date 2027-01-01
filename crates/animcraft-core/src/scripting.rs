//! Kontrak sandbox ekstensi, manifest, izin, dan batas resource JavaScript (Tahap 14).
//!
//! Engine JavaScript (QuickJS-NG / Boa) belum ditambahkan pada workspace ini;
//! modul ini mendefinisikan batas keamanan API host yang terversi di Rust.

/// Versi API host ekstensi Animcraft saat ini.
pub const EXTENSION_API_VERSION: u32 = 1;

/// Batas maksimum memori heap standar untuk satu plugin sandbox (32 MiB).
pub const DEFAULT_MAX_MEMORY_BYTES: u64 = 32 * 1024 * 1024;

/// Batas maksimum waktu eksekusi satu panggilan script (100 ms).
pub const DEFAULT_MAX_EXECUTION_MS: u64 = 100;

/// Hak akses eksplisit yang dapat diminta sebuah ekstensi JavaScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ExtensionPermission {
    ProjectRead,
    ProjectWrite,
    TimelineRead,
    TimelineWrite,
    LayerDraw,
    SvgRead,
    SvgWrite,
    UiPanelRegister,
}

/// Metadata manifest ekstensi yang wajib divalidasi sebelum dimuat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub min_api_version: u32,
    pub permissions: Vec<ExtensionPermission>,
}

impl ExtensionManifest {
    pub fn validate(&self) -> Result<(), ScriptingError> {
        if !is_valid_extension_id(&self.id) {
            return Err(ScriptingError::InvalidExtensionId);
        }
        if self.name.trim().is_empty() || self.version.trim().is_empty() {
            return Err(ScriptingError::InvalidManifest);
        }
        if self.min_api_version == 0 || self.min_api_version > EXTENSION_API_VERSION {
            return Err(ScriptingError::UnsupportedApiVersion(self.min_api_version));
        }
        Ok(())
    }
}

fn is_valid_extension_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
        && !id.starts_with('.')
        && !id.ends_with('.')
}

/// Batas sumber daya eksekusi sandbox untuk satu ekstensi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScriptBudget {
    pub max_memory_bytes: u64,
    pub max_execution_ms: u64,
}

impl Default for ScriptBudget {
    fn default() -> Self {
        Self {
            max_memory_bytes: DEFAULT_MAX_MEMORY_BYTES,
            max_execution_ms: DEFAULT_MAX_EXECUTION_MS,
        }
    }
}

/// Kebijakan izin aktif yang disetujui pengguna bagi sebuah ekstensi.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CapabilityPolicy {
    granted: Vec<ExtensionPermission>,
    pub budget: ScriptBudget,
}

impl CapabilityPolicy {
    pub fn new(granted: Vec<ExtensionPermission>, budget: ScriptBudget) -> Self {
        Self { granted, budget }
    }

    pub fn require(&self, permission: ExtensionPermission) -> Result<(), ScriptingError> {
        if self.granted.contains(&permission) {
            Ok(())
        } else {
            Err(ScriptingError::PermissionDenied(permission))
        }
    }

    pub fn is_granted(&self, permission: ExtensionPermission) -> bool {
        self.granted.contains(&permission)
    }
}

/// Kesalahan validasi manifest atau keamanan sandbox ekstensi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptingError {
    InvalidExtensionId,
    InvalidManifest,
    UnsupportedApiVersion(u32),
    PermissionDenied(ExtensionPermission),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validasi_manifest_ekstensi_dan_versi_api() {
        let manifest = ExtensionManifest {
            id: "com.animcraft.helper-grid".to_string(),
            name: "Helper Grid".to_string(),
            version: "0.1.0".to_string(),
            min_api_version: EXTENSION_API_VERSION,
            permissions: vec![ExtensionPermission::LayerDraw],
        };
        manifest.validate().expect("manifest valid");

        let bad_id = ExtensionManifest {
            id: "BAD ID!".to_string(),
            ..manifest.clone()
        };
        assert_eq!(bad_id.validate(), Err(ScriptingError::InvalidExtensionId));

        let future_api = ExtensionManifest {
            min_api_version: EXTENSION_API_VERSION + 1,
            ..manifest
        };
        assert_eq!(
            future_api.validate(),
            Err(ScriptingError::UnsupportedApiVersion(EXTENSION_API_VERSION + 1))
        );
    }

    #[test]
    fn capability_policy_menolak_izin_yang_tidak_diberikan() {
        let policy = CapabilityPolicy::new(
            vec![ExtensionPermission::TimelineRead],
            ScriptBudget::default(),
        );
        assert!(policy.require(ExtensionPermission::TimelineRead).is_ok());
        assert_eq!(
            policy.require(ExtensionPermission::ProjectWrite),
            Err(ScriptingError::PermissionDenied(ExtensionPermission::ProjectWrite))
        );
    }
}
