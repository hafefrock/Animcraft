//! Model keyframe, easing, interpolasi, dan transformasi 2D untuk Tahap 4.
//!
//! Track skalar generik dirancang agar dapat menggerakkan properti layer raster,
//! transformasi rig, maupun atribut elemen SVG pada tahap berikutnya.

use crate::timeline::FrameIndex;

/// Identitas opaque positif untuk satu keyframe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyframeId(u64);

impl KeyframeId {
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

/// Kurva easing untuk interpolasi dari satu keyframe ke keyframe berikutnya.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Easing {
    Linear,
    Hold,
    EaseIn,
    EaseOut,
    EaseInOut,
    CubicBezier { x1: f64, y1: f64, x2: f64, y2: f64 },
}

impl Easing {
    /// Memvalidasi parameter kurva easing.
    pub fn validate(self) -> Result<(), KeyframeError> {
        if let Self::CubicBezier { x1, y1, x2, y2 } = self {
            if !x1.is_finite() || !y1.is_finite() || !x2.is_finite() || !y2.is_finite() {
                return Err(KeyframeError::NonFiniteValue);
            }
            if !(0.0..=1.0).contains(&x1) || !(0.0..=1.0).contains(&x2) {
                return Err(KeyframeError::InvalidBezierControl);
            }
        }
        Ok(())
    }

    /// Mengevaluasi faktor progres easing untuk `t` pada rentang `[0.0, 1.0]`.
    pub fn evaluate(self, t: f64) -> f64 {
        let clamped = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => clamped,
            Self::Hold => {
                if clamped >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::EaseIn => clamped * clamped,
            Self::EaseOut => 1.0 - (1.0 - clamped) * (1.0 - clamped),
            Self::EaseInOut => {
                if clamped < 0.5 {
                    2.0 * clamped * clamped
                } else {
                    let inv = -2.0 * clamped + 2.0;
                    1.0 - (inv * inv) / 2.0
                }
            }
            Self::CubicBezier { x1, y1, x2, y2 } => sample_cubic_bezier(clamped, x1, y1, x2, y2),
        }
    }
}

fn bezier_coord(u: f64, p1: f64, p2: f64) -> f64 {
    let inv = 1.0 - u;
    3.0 * inv * inv * u * p1 + 3.0 * inv * u * u * p2 + u * u * u
}

fn bezier_deriv(u: f64, p1: f64, p2: f64) -> f64 {
    let inv = 1.0 - u;
    3.0 * inv * inv * p1 + 6.0 * inv * u * (p2 - p1) + 3.0 * u * u * (1.0 - p2)
}

fn sample_cubic_bezier(target_x: f64, x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    if target_x <= 0.0 {
        return 0.0;
    }
    if target_x >= 1.0 {
        return 1.0;
    }

    let mut lo = 0.0;
    let mut hi = 1.0;
    let mut u = target_x;

    for _ in 0..8 {
        let x = bezier_coord(u, x1, x2);
        let diff = x - target_x;
        if diff.abs() < 1e-7 {
            return bezier_coord(u, y1, y2);
        }
        if diff < 0.0 {
            lo = u;
        } else {
            hi = u;
        }
        let deriv = bezier_deriv(u, x1, x2);
        if deriv.abs() > 1e-6 {
            let next = u - diff / deriv;
            if next > lo && next < hi {
                u = next;
                continue;
            }
        }
        u = 0.5 * (lo + hi);
    }

    for _ in 0..16 {
        let mid = 0.5 * (lo + hi);
        let x = bezier_coord(mid, x1, x2);
        if (x - target_x).abs() < 1e-7 {
            return bezier_coord(mid, y1, y2);
        }
        if x < target_x {
            lo = mid;
        } else {
            hi = mid;
        }
    }

    bezier_coord(0.5 * (lo + hi), y1, y2)
}

/// Satu titik keyframe skalar pada track animasi.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keyframe {
    pub id: KeyframeId,
    pub frame: FrameIndex,
    pub value: f64,
    pub easing: Easing,
}

/// Kesalahan operasi keyframe dan tween.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyframeError {
    NonFiniteValue,
    InvalidBezierControl,
    KeyframeNotFound,
    IdExhausted,
}

/// Track animasi skalar terurut berdasarkan frame.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationTrack {
    name: String,
    keyframes: Vec<Keyframe>,
    next_id: u64,
}

impl AnimationTrack {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            keyframes: Vec::new(),
            next_id: 1,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn keyframes(&self) -> &[Keyframe] {
        &self.keyframes
    }

    /// Menambahkan keyframe baru atau mengganti keyframe di indeks frame yang sama.
    pub fn set_keyframe(
        &mut self,
        frame: FrameIndex,
        value: f64,
        easing: Easing,
    ) -> Result<KeyframeId, KeyframeError> {
        if !value.is_finite() {
            return Err(KeyframeError::NonFiniteValue);
        }
        easing.validate()?;

        if let Some(existing) = self.keyframes.iter_mut().find(|kf| kf.frame == frame) {
            existing.value = value;
            existing.easing = easing;
            return Ok(existing.id);
        }

        let id = KeyframeId(self.next_id);
        self.next_id = self.next_id.checked_add(1).ok_or(KeyframeError::IdExhausted)?;
        self.keyframes.push(Keyframe {
            id,
            frame,
            value,
            easing,
        });
        self.keyframes.sort_by_key(|kf| kf.frame);
        Ok(id)
    }

    /// Menghapus keyframe berdasarkan id.
    pub fn remove_keyframe(&mut self, id: KeyframeId) -> Result<Keyframe, KeyframeError> {
        let index = self
            .keyframes
            .iter()
            .position(|kf| kf.id == id)
            .ok_or(KeyframeError::KeyframeNotFound)?;
        Ok(self.keyframes.remove(index))
    }

    /// Mengevaluasi nilai track pada posisi frame kontinu (mendukung sub-frame).
    pub fn sample(&self, frame: f64) -> Option<f64> {
        if !frame.is_finite() || self.keyframes.is_empty() {
            return None;
        }
        let first = self.keyframes.first()?;
        if frame <= f64::from(first.frame.0) {
            return Some(first.value);
        }
        let last = self.keyframes.last()?;
        if frame >= f64::from(last.frame.0) {
            return Some(last.value);
        }

        for pair in self.keyframes.windows(2) {
            let start = pair[0];
            let end = pair[1];
            let start_f = f64::from(start.frame.0);
            let end_f = f64::from(end.frame.0);
            if frame >= start_f && frame <= end_f {
                let span = end_f - start_f;
                if span <= 0.0 {
                    return Some(end.value);
                }
                let raw_t = (frame - start_f) / span;
                let eased = start.easing.evaluate(raw_t);
                return Some(start.value + (end.value - start.value) * eased);
            }
        }

        Some(last.value)
    }
}

/// Transformasi afine 2D standar untuk layer, node SVG, maupun bone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    pub tx: f64,
    pub ty: f64,
    pub rotation_rad: f64,
    pub scale_x: f64,
    pub scale_y: f64,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform2D {
    pub const IDENTITY: Self = Self {
        tx: 0.0,
        ty: 0.0,
        rotation_rad: 0.0,
        scale_x: 1.0,
        scale_y: 1.0,
    };

    pub fn is_finite(self) -> bool {
        self.tx.is_finite()
            && self.ty.is_finite()
            && self.rotation_rad.is_finite()
            && self.scale_x.is_finite()
            && self.scale_y.is_finite()
    }
}

/// Kumpulan track animasi untuk transformasi 2D lengkap.
#[derive(Debug, Clone, PartialEq)]
pub struct TransformTrackSet {
    pub tx: AnimationTrack,
    pub ty: AnimationTrack,
    pub rotation_rad: AnimationTrack,
    pub scale_x: AnimationTrack,
    pub scale_y: AnimationTrack,
}

impl Default for TransformTrackSet {
    fn default() -> Self {
        Self::new()
    }
}

impl TransformTrackSet {
    pub fn new() -> Self {
        Self {
            tx: AnimationTrack::new("tx"),
            ty: AnimationTrack::new("ty"),
            rotation_rad: AnimationTrack::new("rotation_rad"),
            scale_x: AnimationTrack::new("scale_x"),
            scale_y: AnimationTrack::new("scale_y"),
        }
    }

    /// Menggabungkan hasil sample seluruh track transformasi dengan nilai fallback.
    pub fn sample(&self, frame: f64, base: Transform2D) -> Transform2D {
        Transform2D {
            tx: self.tx.sample(frame).unwrap_or(base.tx),
            ty: self.ty.sample(frame).unwrap_or(base.ty),
            rotation_rad: self.rotation_rad.sample(frame).unwrap_or(base.rotation_rad),
            scale_x: self.scale_x.sample(frame).unwrap_or(base.scale_x),
            scale_y: self.scale_y.sample(frame).unwrap_or(base.scale_y),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolasi_linear_hold_dan_clamp() {
        let mut track = AnimationTrack::new("opacity");
        track
            .set_keyframe(FrameIndex(0), 0.0, Easing::Linear)
            .expect("keyframe awal valid");
        track
            .set_keyframe(FrameIndex(10), 100.0, Easing::Hold)
            .expect("keyframe tengah valid");
        track
            .set_keyframe(FrameIndex(20), 20.0, Easing::Linear)
            .expect("keyframe akhir valid");

        assert_eq!(track.sample(-5.0), Some(0.0));
        assert!((track.sample(5.0).expect("nilai valid") - 50.0).abs() < 1e-6);
        assert_eq!(track.sample(15.0), Some(100.0));
        assert_eq!(track.sample(20.0), Some(20.0));
        assert_eq!(track.sample(40.0), Some(20.0));
    }

    #[test]
    fn easing_bezier_dan_validasi_non_finite() {
        let ease = Easing::CubicBezier {
            x1: 0.25,
            y1: 0.1,
            x2: 0.25,
            y2: 1.0,
        };
        ease.validate().expect("bezier valid");
        assert!(ease.evaluate(0.0).abs() < 1e-6);
        assert!((ease.evaluate(1.0) - 1.0).abs() < 1e-6);
        let mid = ease.evaluate(0.5);
        assert!(mid > 0.5 && mid < 1.0);

        let mut track = AnimationTrack::new("x");
        assert_eq!(
            track.set_keyframe(FrameIndex(0), f64::NAN, Easing::Linear),
            Err(KeyframeError::NonFiniteValue)
        );
        let bad_bezier = Easing::CubicBezier {
            x1: 1.5,
            y1: 0.0,
            x2: 0.5,
            y2: 1.0,
        };
        assert_eq!(
            track.set_keyframe(FrameIndex(0), 10.0, bad_bezier),
            Err(KeyframeError::InvalidBezierControl)
        );
    }

    #[test]
    fn sample_transform_track_set_menggunakan_fallback() {
        let mut tracks = TransformTrackSet::new();
        tracks
            .tx
            .set_keyframe(FrameIndex(0), 10.0, Easing::EaseInOut)
            .expect("tx 0 valid");
        tracks
            .tx
            .set_keyframe(FrameIndex(10), 110.0, Easing::Linear)
            .expect("tx 10 valid");

        let sampled = tracks.sample(5.0, Transform2D::IDENTITY);
        assert!((sampled.tx - 60.0).abs() < 1e-6);
        assert!((sampled.scale_x - 1.0).abs() < 1e-6);
        assert!((sampled.scale_y - 1.0).abs() < 1e-6);
    }
}
