//! Backend-neutral GPU and presentation contracts.

use crate::renderer2d::DrawFrame2D;

/// GPU backend family selected by the platform integration layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBackendKind {
    /// Vulkan backend, preferred when available and supported by the device.
    Vulkan,
    /// OpenGL ES fallback for broader Android device compatibility.
    OpenGles,
}

/// Platform preference used when selecting an available backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuBackendPreference {
    /// Prefer Vulkan, then fall back to OpenGL ES.
    Auto,
    /// Require Vulkan; do not silently fall back.
    Vulkan,
    /// Require OpenGL ES.
    OpenGles,
}

/// Pixel format requested for the presentation surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurfaceFormat {
    Rgba8Unorm,
    Bgra8Unorm,
}

/// Dimensions of the drawable surface in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceConfig {
    pub width: u32,
    pub height: u32,
    pub format: SurfaceFormat,
}

impl SurfaceConfig {
    /// Creates a surface configuration, rejecting zero-sized surfaces.
    pub fn new(width: u32, height: u32, format: SurfaceFormat) -> Result<Self, BackendError> {
        if width == 0 || height == 0 {
            return Err(BackendError::InvalidSurfaceSize);
        }
        Ok(Self {
            width,
            height,
            format,
        })
    }
}

/// Features exposed by a concrete GPU implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpuCapabilities {
    pub backend: GpuBackendKind,
    pub max_texture_dimension_2d: u32,
    pub supports_presentation: bool,
    pub supports_indexed_draw: bool,
}

impl GpuCapabilities {
    /// Returns whether this device can run the initial Animcraft 2D pipeline.
    pub const fn supports_animcraft_2d(self) -> bool {
        self.max_texture_dimension_2d > 0
            && self.supports_presentation
            && self.supports_indexed_draw
    }
}

/// Errors shared by GPU setup and frame submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendError {
    InvalidSurfaceSize,
    SurfaceNotConfigured,
    UnsupportedSurfaceFormat,
    InvalidFrame,
    DeviceUnavailable,
}

/// Selects a viable backend from capabilities reported by platform adapters.
///
/// Auto mode deterministically prefers Vulkan and falls back to OpenGL ES.
/// Explicit preferences never silently select a different backend.
pub fn select_backend(
    available: &[GpuCapabilities],
    preference: GpuBackendPreference,
) -> Result<GpuCapabilities, BackendError> {
    let supports = |kind| {
        available
            .iter()
            .copied()
            .find(|capabilities| {
                capabilities.backend == kind && capabilities.supports_animcraft_2d()
            })
    };

    match preference {
        GpuBackendPreference::Auto => supports(GpuBackendKind::Vulkan)
            .or_else(|| supports(GpuBackendKind::OpenGles))
            .ok_or(BackendError::DeviceUnavailable),
        GpuBackendPreference::Vulkan => {
            supports(GpuBackendKind::Vulkan).ok_or(BackendError::DeviceUnavailable)
        }
        GpuBackendPreference::OpenGles => {
            supports(GpuBackendKind::OpenGles).ok_or(BackendError::DeviceUnavailable)
        }
    }
}

/// Contract implemented by a platform-specific GPU backend.
///
/// Android Vulkan/OpenGL ES implementations are intentionally not supplied
/// yet. A backend must configure a real native surface before it can present
/// a frame.
pub trait GpuBackend {
    fn capabilities(&self) -> GpuCapabilities;
    fn configure_surface(&mut self, config: SurfaceConfig) -> Result<(), BackendError>;
    fn present(&mut self, frame: &DrawFrame2D) -> Result<(), BackendError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn capabilities(backend: GpuBackendKind) -> GpuCapabilities {
        GpuCapabilities {
            backend,
            max_texture_dimension_2d: 4096,
            supports_presentation: true,
            supports_indexed_draw: true,
        }
    }

    #[test]
    fn menerima_surface_berukuran_valid() {
        let surface =
            SurfaceConfig::new(1920, 1080, SurfaceFormat::Rgba8Unorm).expect("surface valid");
        assert_eq!(surface.width, 1920);
        assert_eq!(surface.height, 1080);
    }

    #[test]
    fn menolak_surface_dengan_dimensi_nol() {
        assert_eq!(
            SurfaceConfig::new(0, 1080, SurfaceFormat::Rgba8Unorm),
            Err(BackendError::InvalidSurfaceSize)
        );
    }

    #[test]
    fn auto_memilih_vulkan_sebelum_opengl_es() {
        let available = [
            capabilities(GpuBackendKind::OpenGles),
            capabilities(GpuBackendKind::Vulkan),
        ];
        assert_eq!(
            select_backend(&available, GpuBackendPreference::Auto)
                .expect("backend tersedia")
                .backend,
            GpuBackendKind::Vulkan
        );
    }

    #[test]
    fn auto_fallback_ke_opengl_es_jika_vulkan_tidak_mendukung() {
        let mut vulkan = capabilities(GpuBackendKind::Vulkan);
        vulkan.supports_presentation = false;
        let gles = capabilities(GpuBackendKind::OpenGles);
        assert_eq!(
            select_backend(&[vulkan, gles], GpuBackendPreference::Auto)
                .expect("OpenGL ES tersedia")
                .backend,
            GpuBackendKind::OpenGles
        );
    }

    #[test]
    fn preferensi_eksplisit_tidak_melakukan_fallback() {
        let available = [capabilities(GpuBackendKind::OpenGles)];
        assert_eq!(
            select_backend(&available, GpuBackendPreference::Vulkan),
            Err(BackendError::DeviceUnavailable)
        );
    }

    #[test]
    fn menolak_backend_tanpa_indexed_draw() {
        let mut gles = capabilities(GpuBackendKind::OpenGles);
        gles.supports_indexed_draw = false;
        assert_eq!(
            select_backend(&[gles], GpuBackendPreference::Auto),
            Err(BackendError::DeviceUnavailable)
        );
    }
}
