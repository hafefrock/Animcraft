//! Logika inti Animcraft yang tidak bergantung pada Android atau backend GPU.

/// Identitas versi format proyek Animcraft.
pub const PROJECT_FORMAT_VERSION: u32 = 1;

pub mod document;
pub mod drawing;
pub mod history;
pub mod keyframe;
pub mod mesh;
pub mod project_format;
pub mod raster;
pub mod rig;
pub mod timeline;
pub mod vector;

pub use document::{RasterDocument, RasterDocumentError};
pub use drawing::{draw_stroke, Brush, BrushError, StrokeCommand, UndoHistory};
pub use history::{ProjectCommand, ProjectHistory, ProjectHistoryError};
pub use keyframe::{
    AnimationTrack, Easing, Keyframe, KeyframeError, KeyframeId, Transform2D, TransformTrackSet,
};
pub use mesh::{
    BoneSkinMatrix, BoneWeight, DeformableMesh, MeshError, MeshVertex, MAX_INFLUENCES_PER_VERTEX,
};
pub use project_format::{
    crc32, decode_project, encode_project, LoadedProject, ProjectFormatError, MAX_NAME_BYTES,
    MAX_PAYLOAD_BYTES, MAX_PROJECT_DIMENSION, MAX_PROJECT_LAYERS, PROJECT_FILE_MAGIC,
};
pub use raster::{
    LayerCommand, LayerHistory, LayerId, LayerStack, LayerStackError, RasterImage,
    RasterImageError, RasterLayer, Rgba8,
};
pub use rig::{
    solve_two_bone_ik, AngleLimits, Bone, BoneId, RigError, Skeleton2D, TwoBoneIkResult,
    WorldBonePose,
};
pub use timeline::{
    evaluate_onion_skin, CelId, ExposureRange, FrameIndex, LoopMode, OnionSkinConfig,
    OnionSkinDirection, OnionSkinSample, PlaybackClock, PlaybackState, RationalRate, Timeline,
    TimelineCel, TimelineError, TimelineTrack, TrackId,
};
pub use vector::{
    CompatibilityReport, LineCap, LineJoin, PathCommand, Point2D, Rect2D, StrokeStyle,
    UnsupportedFeature, VectorDocument, VectorError, VectorNode, VectorNodeId, VectorPath,
    VectorShape,
};

/// Informasi dasar proyek animasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfo {
    /// Nama proyek yang ditampilkan kepada pengguna.
    pub name: String,
    /// Frame rate proyek dalam frame per detik.
    pub frames_per_second: u32,
    /// Lebar kanvas dalam piksel.
    pub width: u32,
    /// Tinggi kanvas dalam piksel.
    pub height: u32,
}

impl ProjectInfo {
    /// Membuat metadata proyek dan memvalidasi nilai dasarnya.
    pub fn new(
        name: impl Into<String>,
        frames_per_second: u32,
        width: u32,
        height: u32,
    ) -> Result<Self, &'static str> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err("Nama proyek tidak boleh kosong");
        }
        if frames_per_second == 0 {
            return Err("Frame rate harus lebih besar dari nol");
        }
        if width == 0 || height == 0 {
            return Err("Ukuran kanvas harus lebih besar dari nol");
        }

        Ok(Self {
            name,
            frames_per_second,
            width,
            height,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membuat_metadata_proyek_valid() {
        let project = ProjectInfo::new("Animasi pertama", 24, 1920, 1080)
            .expect("metadata proyek seharusnya valid");

        assert_eq!(project.frames_per_second, 24);
        assert_eq!(project.width, 1920);
        assert_eq!(project.height, 1080);
    }

    #[test]
    fn menolak_nama_kosong() {
        assert_eq!(
            ProjectInfo::new("  ", 24, 1920, 1080),
            Err("Nama proyek tidak boleh kosong")
        );
    }

    #[test]
    fn menolak_frame_rate_nol() {
        assert_eq!(
            ProjectInfo::new("Tes", 0, 1920, 1080),
            Err("Frame rate harus lebih besar dari nol")
        );
    }

    #[test]
    fn menolak_kanvas_berukuran_nol() {
        assert_eq!(
            ProjectInfo::new("Tes", 24, 0, 1080),
            Err("Ukuran kanvas harus lebih besar dari nol")
        );
    }
}
