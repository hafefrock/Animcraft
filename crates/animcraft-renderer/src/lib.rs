//! Backend-neutral rendering foundations for Animcraft.
//!
//! This crate defines the GPU boundary and builds validated 2D draw lists.
//! Platform-specific GPU devices and Android surface attachment are implemented
//! by later Stage 1 steps; this crate does not claim to submit pixels yet.

pub mod backend;
pub mod canvas2d;
pub mod gpu;
pub mod renderer2d;
pub mod texture;

pub use backend::{RendererBackend, RendererBackendKind};
pub use canvas2d::{Canvas2DBatch, Canvas2DCommand, Canvas2DError, MAX_CANVAS_COMMANDS_PER_BATCH};
pub use gpu::{
    select_backend, BackendError, GpuBackend, GpuBackendKind, GpuBackendPreference,
    GpuCapabilities, SurfaceConfig, SurfaceFormat,
};
pub use renderer2d::{Color, DrawFrame2D, Rect, Renderer2D, Vertex2D};
pub use texture::{TextureData, TextureDataError, TextureFormat};
