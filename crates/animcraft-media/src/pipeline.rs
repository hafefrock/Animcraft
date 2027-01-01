//! Sesi ekspor video tervalidasi di atas trait `VideoEncoder` (Tahap 13).
//!
//! Menjamin urutan dimensi dan timestamp monotonik sebelum frame dikirim
//! ke adapter encoder nyata (seperti FFmpeg pada tahap integrasi media).

use crate::{MediaError, VideoEncoder, VideoExportConfig, VideoFrame};

/// Status siklus hidup satu sesi ekspor video.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportSessionState {
    Idle,
    Recording,
    Finished,
}

/// Pembungkus aman untuk menjalankan `VideoEncoder` dengan validasi kontrak frame.
pub struct ExportSession<E: VideoEncoder> {
    encoder: E,
    config: Option<VideoExportConfig>,
    state: ExportSessionState,
    frames_written: u64,
    last_pts_us: Option<u64>,
}

impl<E: VideoEncoder> ExportSession<E> {
    pub fn new(encoder: E) -> Self {
        Self {
            encoder,
            config: None,
            state: ExportSessionState::Idle,
            frames_written: 0,
            last_pts_us: None,
        }
    }

    pub const fn state(&self) -> ExportSessionState {
        self.state
    }

    pub const fn frames_written(&self) -> u64 {
        self.frames_written
    }

    pub fn backend_name(&self) -> &'static str {
        self.encoder.backend_name()
    }

    pub fn start(&mut self, config: VideoExportConfig) -> Result<(), MediaError> {
        if self.state != ExportSessionState::Idle {
            return Err(MediaError::InvalidState);
        }
        self.encoder.begin(config)?;
        self.config = Some(config);
        self.state = ExportSessionState::Recording;
        self.frames_written = 0;
        self.last_pts_us = None;
        Ok(())
    }

    pub fn push_frame(&mut self, frame: &VideoFrame) -> Result<(), MediaError> {
        if self.state != ExportSessionState::Recording {
            return Err(MediaError::InvalidState);
        }
        let config = self.config.ok_or(MediaError::InvalidState)?;
        if frame.width() != config.width || frame.height() != config.height {
            return Err(MediaError::FrameDimensionsMismatch);
        }
        if let Some(prev) = self.last_pts_us {
            if frame.presentation_time_us() <= prev {
                return Err(MediaError::NonMonotonicTimestamp);
            }
        }
        self.encoder.push_frame(frame)?;
        self.last_pts_us = Some(frame.presentation_time_us());
        self.frames_written += 1;
        Ok(())
    }

    pub fn finish(&mut self) -> Result<u64, MediaError> {
        if self.state != ExportSessionState::Recording {
            return Err(MediaError::InvalidState);
        }
        self.encoder.finish()?;
        self.state = ExportSessionState::Finished;
        Ok(self.frames_written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rational;

    #[derive(Default)]
    struct DummyEncoder {
        started: bool,
        finished: bool,
        count: u64,
    }

    impl VideoEncoder for DummyEncoder {
        fn backend_name(&self) -> &'static str {
            "dummy-test"
        }

        fn begin(&mut self, _config: VideoExportConfig) -> Result<(), MediaError> {
            self.started = true;
            Ok(())
        }

        fn push_frame(&mut self, _frame: &VideoFrame) -> Result<(), MediaError> {
            self.count += 1;
            Ok(())
        }

        fn finish(&mut self) -> Result<(), MediaError> {
            self.finished = true;
            Ok(())
        }
    }

    #[test]
    fn sesi_ekspor_menjaga_status_dimensi_dan_timestamp_monotonik() {
        let fps = Rational::new(24, 1).expect("fps valid");
        let cfg = VideoExportConfig::new(2, 2, fps, 1_000_000).expect("cfg valid");
        let mut session = ExportSession::new(DummyEncoder::default());

        let f0 = VideoFrame::new(2, 2, 0, vec![0; 16]).expect("f0");
        let f1 = VideoFrame::new(2, 2, 41_667, vec![0; 16]).expect("f1");
        let bad_pts = VideoFrame::new(2, 2, 41_667, vec![0; 16]).expect("bad pts");
        let bad_dim = VideoFrame::new(4, 2, 83_334, vec![0; 32]).expect("bad dim");

        assert_eq!(session.push_frame(&f0), Err(MediaError::InvalidState));
        session.start(cfg).expect("start ok");
        session.push_frame(&f0).expect("f0 ok");
        session.push_frame(&f1).expect("f1 ok");
        assert_eq!(session.push_frame(&bad_pts), Err(MediaError::NonMonotonicTimestamp));
        assert_eq!(session.push_frame(&bad_dim), Err(MediaError::FrameDimensionsMismatch));
        assert_eq!(session.finish(), Ok(2));
        assert_eq!(session.state(), ExportSessionState::Finished);
    }
}
