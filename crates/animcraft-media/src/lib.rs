//! Backend-neutral media contracts for Animcraft.
//!
//! FFmpeg adapters can implement these contracts in a later integration step.
//! This crate does not decode or encode media by itself.

pub mod pipeline;

pub use pipeline::{ExportSession, ExportSessionState};

/// Maximum supported dimension accepted by the initial export contract.
pub const MAX_VIDEO_DIMENSION: u32 = 16_384;

/// Rational frame rate or time base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    pub numerator: u32,
    pub denominator: u32,
}

impl Rational {
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, MediaError> {
        if numerator == 0 || denominator == 0 {
            return Err(MediaError::InvalidRational);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }
}

/// RGBA8 video frame with presentation timestamp in microseconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoFrame {
    width: u32,
    height: u32,
    presentation_time_us: u64,
    rgba8: Vec<u8>,
}

impl VideoFrame {
    pub fn new(
        width: u32,
        height: u32,
        presentation_time_us: u64,
        rgba8: Vec<u8>,
    ) -> Result<Self, MediaError> {
        if width == 0 || height == 0 || width > MAX_VIDEO_DIMENSION || height > MAX_VIDEO_DIMENSION
        {
            return Err(MediaError::InvalidDimensions);
        }
        let expected = usize::try_from(width)
            .ok()
            .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or(MediaError::SizeOverflow)?;
        if rgba8.len() != expected {
            return Err(MediaError::FrameDataLengthMismatch);
        }
        Ok(Self {
            width,
            height,
            presentation_time_us,
            rgba8,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub const fn presentation_time_us(&self) -> u64 {
        self.presentation_time_us
    }

    pub fn rgba8(&self) -> &[u8] {
        &self.rgba8
    }
}

/// Container-neutral video export settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoExportConfig {
    pub width: u32,
    pub height: u32,
    pub frame_rate: Rational,
    pub video_bitrate_bits_per_second: u32,
}

impl VideoExportConfig {
    pub fn new(
        width: u32,
        height: u32,
        frame_rate: Rational,
        video_bitrate_bits_per_second: u32,
    ) -> Result<Self, MediaError> {
        if width == 0 || height == 0 || width > MAX_VIDEO_DIMENSION || height > MAX_VIDEO_DIMENSION
        {
            return Err(MediaError::InvalidDimensions);
        }
        if video_bitrate_bits_per_second == 0 {
            return Err(MediaError::InvalidBitrate);
        }
        Ok(Self {
            width,
            height,
            frame_rate,
            video_bitrate_bits_per_second,
        })
    }
}

/// Errors shared by media import/export adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaError {
    InvalidRational,
    InvalidDimensions,
    InvalidBitrate,
    SizeOverflow,
    FrameDataLengthMismatch,
    FrameDimensionsMismatch,
    NonMonotonicTimestamp,
    InvalidState,
    BackendFailure,
}

/// Stateful video encoder contract. Implementations own codec/container details.
pub trait VideoEncoder {
    fn backend_name(&self) -> &'static str;
    fn begin(&mut self, config: VideoExportConfig) -> Result<(), MediaError>;
    fn push_frame(&mut self, frame: &VideoFrame) -> Result<(), MediaError>;
    fn finish(&mut self) -> Result<(), MediaError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membuat_frame_video_rgba8_valid() {
        let frame = VideoFrame::new(2, 1, 42, vec![255; 8]).expect("frame valid");
        assert_eq!(frame.width(), 2);
        assert_eq!(frame.height(), 1);
        assert_eq!(frame.presentation_time_us(), 42);
        assert_eq!(frame.rgba8().len(), 8);
    }

    #[test]
    fn menolak_data_frame_dengan_panjang_salah() {
        assert_eq!(
            VideoFrame::new(2, 1, 0, vec![0; 7]),
            Err(MediaError::FrameDataLengthMismatch)
        );
    }

    #[test]
    fn menolak_dimensi_frame_nol() {
        assert_eq!(
            VideoFrame::new(0, 1, 0, Vec::new()),
            Err(MediaError::InvalidDimensions)
        );
    }

    #[test]
    fn membuat_konfigurasi_ekspor_valid() {
        let fps = Rational::new(24, 1).expect("frame rate valid");
        let config =
            VideoExportConfig::new(1920, 1080, fps, 8_000_000).expect("export config valid");
        assert_eq!(config.frame_rate, fps);
        assert_eq!(config.width, 1920);
    }

    #[test]
    fn menolak_rational_dengan_nol() {
        assert_eq!(Rational::new(24, 0), Err(MediaError::InvalidRational));
    }

    #[test]
    fn menolak_bitrate_nol() {
        let fps = Rational::new(30, 1).expect("frame rate valid");
        assert_eq!(
            VideoExportConfig::new(1280, 720, fps, 0),
            Err(MediaError::InvalidBitrate)
        );
    }
}
