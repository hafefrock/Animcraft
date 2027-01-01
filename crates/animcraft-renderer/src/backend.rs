//! Backend selection and submission contract for native 2D renderers.
//!
//! This contract is intentionally independent of Skia/GLES implementation
//! details. Concrete backends must own their platform surface/thread lifecycle.

use crate::gpu::BackendError;
use crate::renderer2d::DrawFrame2D;

/// Native 2D rendering implementation selected by the platform host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererBackendKind {
    /// Skia is the target native 2D graphics engine.
    Skia,
    /// Existing Android OpenGL ES implementation retained during migration.
    OpenGles2,
}

/// Contract for a concrete frame renderer.
///
/// Implementations must validate frames before submission and enforce their
/// own render-thread and surface ownership rules.
pub trait RendererBackend {
    fn kind(&self) -> RendererBackendKind;
    fn render_frame(&mut self, frame: &DrawFrame2D) -> Result<(), BackendError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer2d::{Color, Rect, Renderer2D};

    struct RecordingBackend {
        kind: RendererBackendKind,
        submitted_frames: usize,
    }

    impl RendererBackend for RecordingBackend {
        fn kind(&self) -> RendererBackendKind {
            self.kind
        }

        fn render_frame(&mut self, frame: &DrawFrame2D) -> Result<(), BackendError> {
            frame.validate().map_err(|_| BackendError::InvalidFrame)?;
            self.submitted_frames += 1;
            Ok(())
        }
    }

    #[test]
    fn contract_menerima_frame_valid_dan_melaporkan_backend() {
        let mut builder = Renderer2D::new(64, 64).expect("viewport valid");
        builder
            .fill_rect(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 16.0,
                    height: 16.0,
                },
                Color::WHITE,
            )
            .expect("rectangle valid");
        let frame = builder.finish();
        let mut backend = RecordingBackend {
            kind: RendererBackendKind::Skia,
            submitted_frames: 0,
        };

        assert_eq!(backend.kind(), RendererBackendKind::Skia);
        backend.render_frame(&frame).expect("frame valid");
        assert_eq!(backend.submitted_frames, 1);
    }

    #[test]
    fn contract_menolak_frame_tidak_valid() {
        let frame = DrawFrame2D {
            viewport_width: 0,
            viewport_height: 64,
            vertices: Vec::new(),
            indices: Vec::new(),
        };
        let mut backend = RecordingBackend {
            kind: RendererBackendKind::OpenGles2,
            submitted_frames: 0,
        };

        assert_eq!(
            backend.render_frame(&frame),
            Err(BackendError::InvalidFrame)
        );
        assert_eq!(backend.submitted_frames, 0);
    }
}
