//! Model timeline frame-by-frame, exposure sheet, onion skin, dan playback clock.
//!
//! Dirancang deterministik dan bebas ketergantungan platform agar dapat diuji
//! langsung di host Rust sebelum dihubungkan ke JNI atau UI Android.

use crate::raster::Rgba8;

const MICROS_PER_SECOND: u128 = 1_000_000;

/// Identitas opaque positif untuk satu track timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TrackId(u64);

impl TrackId {
    pub const fn from_raw(value: u64) -> Option<Self> {
        if value == 0 {
            None
        } else {
            Some(Self(value))
        }
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Identitas opaque positif untuk satu cel pada track timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CelId(u64);

impl CelId {
    pub const fn from_raw(value: u64) -> Option<Self> {
        if value == 0 {
            None
        } else {
            Some(Self(value))
        }
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Indeks frame berbasis nol pada timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FrameIndex(pub u32);

/// Laju frame rasional (`numerator / denominator` frame per detik).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RationalRate {
    pub numerator: u32,
    pub denominator: u32,
}

impl RationalRate {
    pub fn new(numerator: u32, denominator: u32) -> Result<Self, TimelineError> {
        if numerator == 0 || denominator == 0 {
            return Err(TimelineError::InvalidFrameRate);
        }
        Ok(Self {
            numerator,
            denominator,
        })
    }

    pub const FPS_12: Self = Self {
        numerator: 12,
        denominator: 1,
    };

    pub const FPS_24: Self = Self {
        numerator: 24,
        denominator: 1,
    };

    pub const FPS_30: Self = Self {
        numerator: 30,
        denominator: 1,
    };
}

/// Rentang frame yang ditempati satu cel (`start_frame` selama `duration_frames`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExposureRange {
    pub start_frame: u32,
    pub duration_frames: u32,
}

impl ExposureRange {
    pub fn new(start_frame: u32, duration_frames: u32) -> Result<Self, TimelineError> {
        if duration_frames == 0 {
            return Err(TimelineError::ZeroDuration);
        }
        if start_frame.checked_add(duration_frames).is_none() {
            return Err(TimelineError::FrameOverflow);
        }
        Ok(Self {
            start_frame,
            duration_frames,
        })
    }

    pub const fn end_exclusive(self) -> u32 {
        self.start_frame + self.duration_frames
    }

    pub const fn contains(self, frame: u32) -> bool {
        frame >= self.start_frame && frame < self.end_exclusive()
    }

    pub const fn overlaps(self, other: Self) -> bool {
        self.start_frame < other.end_exclusive() && other.start_frame < self.end_exclusive()
    }
}

/// Satu cel gambar pada exposure sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimelineCel {
    pub id: CelId,
    pub range: ExposureRange,
    /// Referensi konten gambar/layer stack eksternal milik dokumen.
    pub content_id: u64,
}

/// Satu track timeline yang menyimpan cel secara terurut dan tidak tumpang tindih.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineTrack {
    id: TrackId,
    name: String,
    visible: bool,
    locked: bool,
    opacity: u8,
    cels: Vec<TimelineCel>,
}

impl TimelineTrack {
    pub const fn id(&self) -> TrackId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    pub fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    pub const fn is_locked(&self) -> bool {
        self.locked
    }

    pub fn set_locked(&mut self, locked: bool) {
        self.locked = locked;
    }

    pub const fn opacity(&self) -> u8 {
        self.opacity
    }

    pub fn set_opacity(&mut self, opacity: u8) {
        self.opacity = opacity;
    }

    pub fn cels(&self) -> &[TimelineCel] {
        &self.cels
    }

    pub fn cel_at(&self, frame: FrameIndex) -> Option<&TimelineCel> {
        self.cels.iter().find(|cel| cel.range.contains(frame.0))
    }

    fn check_no_overlap(
        &self,
        range: ExposureRange,
        ignore: Option<CelId>,
    ) -> Result<(), TimelineError> {
        for cel in &self.cels {
            if Some(cel.id) == ignore {
                continue;
            }
            if cel.range.overlaps(range) {
                return Err(TimelineError::CelOverlap);
            }
        }
        Ok(())
    }

    fn sort_cels(&mut self) {
        self.cels.sort_by_key(|cel| cel.range.start_frame);
    }
}

/// Konfigurasi efek onion skin untuk menampilkan frame tetangga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnionSkinConfig {
    pub enabled: bool,
    pub prev_frames: u8,
    pub next_frames: u8,
    pub prev_tint: Rgba8,
    pub next_tint: Rgba8,
    pub base_opacity: u8,
}

impl Default for OnionSkinConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            prev_frames: 2,
            next_frames: 1,
            prev_tint: Rgba8::rgba(235, 85, 75, 255),
            next_tint: Rgba8::rgba(60, 155, 240, 255),
            base_opacity: 140,
        }
    }
}

/// Arah relatif sampel onion skin terhadap frame aktif.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnionSkinDirection {
    Previous,
    Next,
}

/// Satu sampel frame referensi yang siap dikompositkan renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnionSkinSample {
    pub frame: FrameIndex,
    pub direction: OnionSkinDirection,
    pub opacity: u8,
    pub tint: Rgba8,
}

/// Menghasilkan daftar sampel onion skin secara deterministik di sekitar frame aktif.
pub fn evaluate_onion_skin(
    config: OnionSkinConfig,
    current_frame: FrameIndex,
    total_frames: u32,
) -> Vec<OnionSkinSample> {
    if !config.enabled || config.base_opacity == 0 || total_frames == 0 {
        return Vec::new();
    }

    let mut samples = Vec::new();
    let max_prev = u32::from(config.prev_frames);
    for distance in (1..=max_prev).rev() {
        if let Some(prev) = current_frame.0.checked_sub(distance) {
            if prev < total_frames {
                samples.push(OnionSkinSample {
                    frame: FrameIndex(prev),
                    direction: OnionSkinDirection::Previous,
                    opacity: decayed_opacity(config.base_opacity, distance),
                    tint: config.prev_tint,
                });
            }
        }
    }

    let max_next = u32::from(config.next_frames);
    for distance in 1..=max_next {
        if let Some(next) = current_frame.0.checked_add(distance) {
            if next < total_frames {
                samples.push(OnionSkinSample {
                    frame: FrameIndex(next),
                    direction: OnionSkinDirection::Next,
                    opacity: decayed_opacity(config.base_opacity, distance),
                    tint: config.next_tint,
                });
            }
        }
    }

    samples
}

fn decayed_opacity(base: u8, distance: u32) -> u8 {
    let scaled = u32::from(base) / distance.saturating_add(1);
    u8::try_from(scaled).unwrap_or(u8::MAX)
}

/// Status pemutaran timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackState {
    Stopped,
    Playing,
    Paused,
}

/// Perilaku playback ketika mencapai akhir timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopMode {
    Once,
    Loop,
}

/// Jam playback deterministik berbasis aritmetika rasional `u128`.
///
/// Nilai `frame_accumulator` menyimpan pecahan frame dengan penyebut
/// `1_000_000 * denominator` sehingga tidak terjadi drift floating-point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackClock {
    state: PlaybackState,
    loop_mode: LoopMode,
    current_frame: FrameIndex,
    frame_accumulator: u128,
}

impl Default for PlaybackClock {
    fn default() -> Self {
        Self::new(LoopMode::Loop)
    }
}

impl PlaybackClock {
    pub const fn new(loop_mode: LoopMode) -> Self {
        Self {
            state: PlaybackState::Stopped,
            loop_mode,
            current_frame: FrameIndex(0),
            frame_accumulator: 0,
        }
    }

    pub const fn state(&self) -> PlaybackState {
        self.state
    }

    pub const fn loop_mode(&self) -> LoopMode {
        self.loop_mode
    }

    pub fn set_loop_mode(&mut self, mode: LoopMode) {
        self.loop_mode = mode;
    }

    pub const fn current_frame(&self) -> FrameIndex {
        self.current_frame
    }

    pub fn play(&mut self) {
        self.state = PlaybackState::Playing;
    }

    pub fn pause(&mut self) {
        if self.state == PlaybackState::Playing {
            self.state = PlaybackState::Paused;
        }
    }

    pub fn stop(&mut self) {
        self.state = PlaybackState::Stopped;
        self.current_frame = FrameIndex(0);
        self.frame_accumulator = 0;
    }

    pub fn seek(&mut self, frame: FrameIndex, total_frames: u32) -> Result<(), TimelineError> {
        if total_frames == 0 || frame.0 >= total_frames {
            return Err(TimelineError::FrameOutOfBounds);
        }
        self.current_frame = frame;
        self.frame_accumulator = 0;
        Ok(())
    }

    /// Memajukan clock sebesar `delta_us` mikrodetik ketika status `Playing`.
    pub fn advance(&mut self, delta_us: u64, rate: RationalRate, total_frames: u32) -> FrameIndex {
        if self.state != PlaybackState::Playing || total_frames == 0 {
            return self.current_frame;
        }

        let unit = MICROS_PER_SECOND * u128::from(rate.denominator);
        let added = u128::from(delta_us) * u128::from(rate.numerator);
        self.frame_accumulator = self.frame_accumulator.saturating_add(added);

        let step = self.frame_accumulator / unit;
        if step == 0 {
            return self.current_frame;
        }
        self.frame_accumulator %= unit;

        let total = u128::from(total_frames);
        let next = u128::from(self.current_frame.0).saturating_add(step);
        match self.loop_mode {
            LoopMode::Loop => {
                let wrapped = (next % total) as u32;
                self.current_frame = FrameIndex(wrapped);
            }
            LoopMode::Once => {
                if next >= total {
                    self.current_frame = FrameIndex(total_frames - 1);
                    self.state = PlaybackState::Stopped;
                    self.frame_accumulator = 0;
                } else {
                    self.current_frame = FrameIndex(next as u32);
                }
            }
        }
        self.current_frame
    }
}

/// Kesalahan operasi pada model timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimelineError {
    InvalidFrameRate,
    ZeroTotalFrames,
    ZeroDuration,
    FrameOverflow,
    FrameOutOfBounds,
    TrackNotFound,
    CelNotFound,
    CelOverlap,
    IdExhausted,
}

/// Kontainer utama timeline frame-by-frame Animcraft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timeline {
    frame_rate: RationalRate,
    total_frames: u32,
    tracks: Vec<TimelineTrack>,
    next_track_id: u64,
    next_cel_id: u64,
    pub onion_skin: OnionSkinConfig,
    pub clock: PlaybackClock,
}

impl Timeline {
    pub fn new(frame_rate: RationalRate, total_frames: u32) -> Result<Self, TimelineError> {
        if frame_rate.numerator == 0 || frame_rate.denominator == 0 {
            return Err(TimelineError::InvalidFrameRate);
        }
        if total_frames == 0 {
            return Err(TimelineError::ZeroTotalFrames);
        }
        Ok(Self {
            frame_rate,
            total_frames,
            tracks: Vec::new(),
            next_track_id: 1,
            next_cel_id: 1,
            onion_skin: OnionSkinConfig::default(),
            clock: PlaybackClock::new(LoopMode::Loop),
        })
    }

    pub const fn frame_rate(&self) -> RationalRate {
        self.frame_rate
    }

    pub const fn total_frames(&self) -> u32 {
        self.total_frames
    }

    pub fn set_frame_rate(&mut self, rate: RationalRate) -> Result<(), TimelineError> {
        if rate.numerator == 0 || rate.denominator == 0 {
            return Err(TimelineError::InvalidFrameRate);
        }
        self.frame_rate = rate;
        Ok(())
    }

    pub fn set_total_frames(&mut self, total_frames: u32) -> Result<(), TimelineError> {
        if total_frames == 0 {
            return Err(TimelineError::ZeroTotalFrames);
        }
        self.total_frames = total_frames;
        if self.clock.current_frame().0 >= total_frames {
            self.clock.seek(FrameIndex(total_frames - 1), total_frames)?;
        }
        Ok(())
    }

    pub fn tracks(&self) -> &[TimelineTrack] {
        &self.tracks
    }

    pub fn track(&self, id: TrackId) -> Option<&TimelineTrack> {
        self.tracks.iter().find(|track| track.id == id)
    }

    pub fn track_mut(&mut self, id: TrackId) -> Option<&mut TimelineTrack> {
        self.tracks.iter_mut().find(|track| track.id == id)
    }

    pub fn add_track(&mut self, name: impl Into<String>) -> Result<TrackId, TimelineError> {
        let id = TrackId(self.next_track_id);
        self.next_track_id = self
            .next_track_id
            .checked_add(1)
            .ok_or(TimelineError::IdExhausted)?;
        self.tracks.push(TimelineTrack {
            id,
            name: name.into(),
            visible: true,
            locked: false,
            opacity: u8::MAX,
            cels: Vec::new(),
        });
        Ok(id)
    }

    pub fn remove_track(&mut self, id: TrackId) -> Option<TimelineTrack> {
        let index = self.tracks.iter().position(|track| track.id == id)?;
        Some(self.tracks.remove(index))
    }

    pub fn insert_cel(
        &mut self,
        track_id: TrackId,
        range: ExposureRange,
        content_id: u64,
    ) -> Result<CelId, TimelineError> {
        if range.end_exclusive() > self.total_frames {
            return Err(TimelineError::FrameOutOfBounds);
        }
        let next_id = self.next_cel_id;
        let updated_next = next_id.checked_add(1).ok_or(TimelineError::IdExhausted)?;
        let track = self
            .tracks
            .iter_mut()
            .find(|track| track.id == track_id)
            .ok_or(TimelineError::TrackNotFound)?;
        track.check_no_overlap(range, None)?;
        let cel_id = CelId(next_id);
        self.next_cel_id = updated_next;
        track.cels.push(TimelineCel {
            id: cel_id,
            range,
            content_id,
        });
        track.sort_cels();
        Ok(cel_id)
    }

    pub fn move_cel(
        &mut self,
        track_id: TrackId,
        cel_id: CelId,
        new_start_frame: u32,
    ) -> Result<(), TimelineError> {
        let total = self.total_frames;
        let track = self
            .tracks
            .iter_mut()
            .find(|track| track.id == track_id)
            .ok_or(TimelineError::TrackNotFound)?;
        let index = track
            .cels
            .iter()
            .position(|cel| cel.id == cel_id)
            .ok_or(TimelineError::CelNotFound)?;
        let new_range =
            ExposureRange::new(new_start_frame, track.cels[index].range.duration_frames)?;
        if new_range.end_exclusive() > total {
            return Err(TimelineError::FrameOutOfBounds);
        }
        track.check_no_overlap(new_range, Some(cel_id))?;
        track.cels[index].range = new_range;
        track.sort_cels();
        Ok(())
    }

    pub fn resize_cel_exposure(
        &mut self,
        track_id: TrackId,
        cel_id: CelId,
        new_duration_frames: u32,
    ) -> Result<(), TimelineError> {
        let total = self.total_frames;
        let track = self
            .tracks
            .iter_mut()
            .find(|track| track.id == track_id)
            .ok_or(TimelineError::TrackNotFound)?;
        let index = track
            .cels
            .iter()
            .position(|cel| cel.id == cel_id)
            .ok_or(TimelineError::CelNotFound)?;
        let new_range =
            ExposureRange::new(track.cels[index].range.start_frame, new_duration_frames)?;
        if new_range.end_exclusive() > total {
            return Err(TimelineError::FrameOutOfBounds);
        }
        track.check_no_overlap(new_range, Some(cel_id))?;
        track.cels[index].range = new_range;
        Ok(())
    }

    pub fn remove_cel(
        &mut self,
        track_id: TrackId,
        cel_id: CelId,
    ) -> Result<TimelineCel, TimelineError> {
        let track = self
            .tracks
            .iter_mut()
            .find(|track| track.id == track_id)
            .ok_or(TimelineError::TrackNotFound)?;
        let index = track
            .cels
            .iter()
            .position(|cel| cel.id == cel_id)
            .ok_or(TimelineError::CelNotFound)?;
        Ok(track.cels.remove(index))
    }

    pub fn active_onion_skin_samples(&self) -> Vec<OnionSkinSample> {
        evaluate_onion_skin(
            self.onion_skin,
            self.clock.current_frame(),
            self.total_frames,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invarian_cel_tidak_tumpang_tindih_dan_terurut() {
        let mut timeline = Timeline::new(RationalRate::FPS_24, 12).expect("timeline valid");
        let track_id = timeline.add_track("Karakter").expect("track valid");
        let cel_a = timeline
            .insert_cel(track_id, ExposureRange::new(0, 3).expect("range valid"), 101)
            .expect("cel a valid");
        let cel_b = timeline
            .insert_cel(track_id, ExposureRange::new(5, 2).expect("range valid"), 102)
            .expect("cel b valid");

        assert_eq!(
            timeline.insert_cel(track_id, ExposureRange::new(2, 2).expect("range valid"), 103),
            Err(TimelineError::CelOverlap)
        );
        assert_eq!(
            timeline.resize_cel_exposure(track_id, cel_a, 6),
            Err(TimelineError::CelOverlap)
        );
        timeline
            .move_cel(track_id, cel_b, 3)
            .expect("cel b pindah tepat setelah cel a");

        let track = timeline.track(track_id).expect("track ada");
        assert_eq!(track.cel_at(FrameIndex(2)).map(|cel| cel.id), Some(cel_a));
        assert_eq!(track.cel_at(FrameIndex(3)).map(|cel| cel.id), Some(cel_b));
        assert_eq!(track.cel_at(FrameIndex(10)), None);
    }

    #[test]
    fn playback_clock_akurat_tanpa_drift_pada_24fps_dan_ntsc() {
        let mut clock = PlaybackClock::new(LoopMode::Loop);
        clock.play();
        // 24 frame @ 24fps = 1 detik = 1_000_000 us.
        for _ in 0..24 {
            clock.advance(41_667, RationalRate::FPS_24, 24);
        }
        assert_eq!(clock.current_frame(), FrameIndex(0));

        let ntsc = RationalRate::new(30_000, 1_001).expect("ntsc valid");
        let mut once_clock = PlaybackClock::new(LoopMode::Once);
        once_clock.play();
        assert_eq!(once_clock.advance(5_000_000, ntsc, 10), FrameIndex(9));
        assert_eq!(once_clock.state(), PlaybackState::Stopped);
    }

    #[test]
    fn onion_skin_mematuhi_batas_awal_dan_akhir_timeline() {
        let config = OnionSkinConfig {
            enabled: true,
            prev_frames: 2,
            next_frames: 2,
            base_opacity: 120,
            ..OnionSkinConfig::default()
        };

        let at_start = evaluate_onion_skin(config, FrameIndex(0), 5);
        assert_eq!(
            at_start.iter().map(|s| s.frame.0).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(at_start[0].direction, OnionSkinDirection::Next);
        assert!(at_start[0].opacity > at_start[1].opacity);

        let at_end = evaluate_onion_skin(config, FrameIndex(4), 5);
        assert_eq!(
            at_end.iter().map(|s| s.frame.0).collect::<Vec<_>>(),
            vec![2, 3]
        );
        assert_eq!(at_end[0].direction, OnionSkinDirection::Previous);
    }

    #[test]
    fn menolak_parameter_timeline_tidak_valid() {
        assert_eq!(RationalRate::new(0, 1), Err(TimelineError::InvalidFrameRate));
        assert_eq!(
            Timeline::new(RationalRate::FPS_24, 0),
            Err(TimelineError::ZeroTotalFrames)
        );
        assert_eq!(ExposureRange::new(0, 0), Err(TimelineError::ZeroDuration));
    }
}
