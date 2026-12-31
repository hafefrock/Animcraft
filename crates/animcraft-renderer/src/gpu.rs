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

/// Errors shared by GPU setup and frame submission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendError {
    InvalidSurfaceSize,
    SurfaceNotConfigured,
    UnsupportedSurfaceFormat,
    InvalidFrame,
    DeviceUnavailable,
}

/// Contract implemented by a platform-specific GPU backend.
///
/// Android Vulkan/OpenGL ES implementations are intentionally not supplied in
/// this first contract slice. A backend must configure a real native surface
/// before it can present a frame.
pub trait GpuBackend {
    fn capabilities(&self) -> GpuCapabilities;
    fn configure_surface(&mut self, config: SurfaceConfig) -> Result<(), BackendError>;
    fn present(&mut self, frame: &DrawFrame2D) -> Result<(), BackendError>;
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
