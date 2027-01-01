//! Model audio timeline, ekstraksi waveform, dan trek lip-sync viseme (Tahap 12).
//!
//! Decoder/encoder audio platform maupun FFmpeg berada di luar modul core ini.

/// Klip audio yang ditempatkan pada timeline proyek dalam satuan mikrodetik.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AudioClip {
    pub id: u64,
    pub name: String,
    pub start_us: u64,
    pub duration_us: u64,
    pub sample_rate_hz: u32,
    pub channels: u16,
    pub muted: bool,
    pub volume_percent: u8,
}

impl AudioClip {
    pub fn validate(&self) -> Result<(), AudioError> {
        if self.id == 0 {
            return Err(AudioError::InvalidId);
        }
        if self.duration_us == 0 {
            return Err(AudioError::ZeroDuration);
        }
        if self.start_us.checked_add(self.duration_us).is_none() {
            return Err(AudioError::TimeOverflow);
        }
        if self.sample_rate_hz == 0 || self.channels == 0 {
            return Err(AudioError::InvalidAudioFormat);
        }
        if self.volume_percent > 200 {
            return Err(AudioError::InvalidVolume);
        }
        Ok(())
    }

    pub const fn end_us(&self) -> u64 {
        self.start_us.saturating_add(self.duration_us)
    }

    pub const fn contains_us(&self, time_us: u64) -> bool {
        time_us >= self.start_us && time_us < self.end_us()
    }
}

/// Puncak amplitudo ternormalisasi `[0.0, 1.0]` untuk satu kolom tampilan waveform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaveformPeak {
    pub min: f32,
    pub max: f32,
}

/// Mengekstrak ringkasan waveform deterministik dari sampel PCM `i16` interleaved.
pub fn extract_waveform_peaks(
    samples: &[i16],
    channels: u16,
    buckets: usize,
) -> Result<Vec<WaveformPeak>, AudioError> {
    if channels == 0 {
        return Err(AudioError::InvalidAudioFormat);
    }
    if buckets == 0 {
        return Err(AudioError::ZeroBuckets);
    }
    let ch = usize::from(channels);
    let total_frames = samples.len() / ch;
    if total_frames == 0 {
        return Ok(vec![WaveformPeak { min: 0.0, max: 0.0 }; buckets]);
    }

    let mut peaks = Vec::with_capacity(buckets);
    for bucket in 0..buckets {
        let start_frame = bucket * total_frames / buckets;
        let end_frame = ((bucket + 1) * total_frames / buckets).clamp(start_frame + 1, total_frames);
        let mut min_val = 1.0f32;
        let mut max_val = -1.0f32;

        for frame in start_frame..end_frame {
            let base = frame * ch;
            let mut sum = 0.0f32;
            for offset in 0..ch {
                sum += f32::from(samples[base + offset]) / 32_768.0;
            }
            let mono = (sum / ch as f32).clamp(-1.0, 1.0);
            if mono < min_val {
                min_val = mono;
            }
            if mono > max_val {
                max_val = mono;
            }
        }
        peaks.push(WaveformPeak {
            min: min_val,
            max: max_val,
        });
    }
    Ok(peaks)
}

/// Bentuk mulut standar (viseme) untuk sinkronisasi bibir (lip-sync).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Viseme {
    Rest,
    A,
    E,
    I,
    O,
    U,
    FV,
    L,
    MBP,
    WQ,
}

/// Satu penanda viseme pada trek lip-sync.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LipSyncCue {
    pub time_us: u64,
    pub viseme: Viseme,
}

/// Trek cue lip-sync terurut berdasarkan waktu.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LipSyncTrack {
    cues: Vec<LipSyncCue>,
}

impl LipSyncTrack {
    pub fn new() -> Self {
        Self { cues: Vec::new() }
    }

    pub fn cues(&self) -> &[LipSyncCue] {
        &self.cues
    }

    pub fn set_cue(&mut self, time_us: u64, viseme: Viseme) {
        if let Some(existing) = self.cues.iter_mut().find(|c| c.time_us == time_us) {
            existing.viseme = viseme;
            return;
        }
        self.cues.push(LipSyncCue { time_us, viseme });
        self.cues.sort_by_key(|c| c.time_us);
    }

    /// Mengembalikan viseme aktif pada `time_us` (default `Rest` sebelum cue pertama).
    pub fn viseme_at(&self, time_us: u64) -> Viseme {
        let mut active = Viseme::Rest;
        for cue in &self.cues {
            if cue.time_us <= time_us {
                active = cue.viseme;
            } else {
                break;
            }
        }
        active
    }
}

/// Kesalahan validasi audio dan waveform.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioError {
    InvalidId,
    ZeroDuration,
    TimeOverflow,
    InvalidAudioFormat,
    InvalidVolume,
    ZeroBuckets,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validasi_klip_audio_dan_ekstraksi_waveform() {
        let clip = AudioClip {
            id: 1,
            name: "Dialog".to_string(),
            start_us: 100_000,
            duration_us: 500_000,
            sample_rate_hz: 48_000,
            channels: 2,
            muted: false,
            volume_percent: 100,
        };
        clip.validate().expect("klip valid");
        assert!(clip.contains_us(150_000));
        assert!(!clip.contains_us(600_000));

        let pcm = [0i16, 0, 16_384, 16_384, -16_384, -16_384, 0, 0];
        let peaks = extract_waveform_peaks(&pcm, 2, 2).expect("peaks valid");
        assert_eq!(peaks.len(), 2);
        assert!(peaks[0].max > 0.45);
        assert!(peaks[1].min < -0.45);
    }

    #[test]
    fn lip_sync_track_terurut_dan_mengembalikan_viseme_aktif() {
        let mut track = LipSyncTrack::new();
        track.set_cue(200_000, Viseme::O);
        track.set_cue(50_000, Viseme::A);
        track.set_cue(50_000, Viseme::E);

        assert_eq!(track.viseme_at(0), Viseme::Rest);
        assert_eq!(track.viseme_at(50_000), Viseme::E);
        assert_eq!(track.viseme_at(150_000), Viseme::E);
        assert_eq!(track.viseme_at(250_000), Viseme::O);
    }
}
