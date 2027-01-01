//! Model skeleton 2D, forward kinematics, dan two-bone inverse kinematics (Tahap 6).
//!
//! Seluruh sudut memakai satuan radian. Penyelesaian IK bersifat analitik dan
//! deterministik tanpa iterasi mahal atau ketergantungan crate eksternal.

use std::f64::consts::PI;

use crate::vector::Point2D;

/// Identitas opaque positif untuk satu tulang (bone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoneId(u64);

impl BoneId {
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

/// Batas sudut rotasi lokal tulang dalam radian.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AngleLimits {
    pub min_rad: f64,
    pub max_rad: f64,
}

impl AngleLimits {
    pub fn new(min_rad: f64, max_rad: f64) -> Result<Self, RigError> {
        if !min_rad.is_finite() || !max_rad.is_finite() {
            return Err(RigError::NonFiniteValue);
        }
        if min_rad > max_rad {
            return Err(RigError::InvalidAngleLimits);
        }
        Ok(Self { min_rad, max_rad })
    }

    pub fn clamp(self, angle_rad: f64) -> f64 {
        angle_rad.clamp(self.min_rad, self.max_rad)
    }
}

/// Satu tulang dalam hierarki skeleton 2D.
#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    pub id: BoneId,
    pub name: String,
    pub parent: Option<BoneId>,
    pub length: f64,
    pub rest_angle_rad: f64,
    pub local_angle_rad: f64,
    pub limits: Option<AngleLimits>,
}

/// Hasil evaluasi pose dunia untuk satu tulang.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBonePose {
    pub start: Point2D,
    pub end: Point2D,
    pub world_angle_rad: f64,
}

/// Hasil penyelesaian IK dua tulang (sudut dunia bahu dan sudut lokal siku).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoBoneIkResult {
    pub shoulder_world_angle_rad: f64,
    pub elbow_local_angle_rad: f64,
    pub target_clamped: bool,
}

/// Kesalahan operasi rigging dan inverse kinematics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RigError {
    NonFiniteValue,
    InvalidBoneLength,
    InvalidAngleLimits,
    BoneNotFound,
    IdExhausted,
}

/// Hierarki skeleton 2D tervalidasi (parent selalu mendahului child).
#[derive(Debug, Clone, PartialEq)]
pub struct Skeleton2D {
    origin: Point2D,
    bones: Vec<Bone>,
    next_id: u64,
}

impl Skeleton2D {
    pub fn new(origin: Point2D) -> Result<Self, RigError> {
        if !origin.is_finite() {
            return Err(RigError::NonFiniteValue);
        }
        Ok(Self {
            origin,
            bones: Vec::new(),
            next_id: 1,
        })
    }

    pub const fn origin(&self) -> Point2D {
        self.origin
    }

    pub fn bones(&self) -> &[Bone] {
        &self.bones
    }

    pub fn bone(&self, id: BoneId) -> Option<&Bone> {
        self.bones.iter().find(|b| b.id == id)
    }

    pub fn add_bone(
        &mut self,
        name: impl Into<String>,
        parent: Option<BoneId>,
        length: f64,
        rest_angle_rad: f64,
        limits: Option<AngleLimits>,
    ) -> Result<BoneId, RigError> {
        if !length.is_finite() || length <= 0.0 {
            return Err(RigError::InvalidBoneLength);
        }
        if !rest_angle_rad.is_finite() {
            return Err(RigError::NonFiniteValue);
        }
        if let Some(parent_id) = parent {
            if !self.bones.iter().any(|b| b.id == parent_id) {
                return Err(RigError::BoneNotFound);
            }
        }
        let id = BoneId(self.next_id);
        self.next_id = self.next_id.checked_add(1).ok_or(RigError::IdExhausted)?;
        self.bones.push(Bone {
            id,
            name: name.into(),
            parent,
            length,
            rest_angle_rad,
            local_angle_rad: 0.0,
            limits,
        });
        Ok(id)
    }

    pub fn set_local_angle(&mut self, id: BoneId, angle_rad: f64) -> Result<f64, RigError> {
        if !angle_rad.is_finite() {
            return Err(RigError::NonFiniteValue);
        }
        let bone = self
            .bones
            .iter_mut()
            .find(|b| b.id == id)
            .ok_or(RigError::BoneNotFound)?;
        let applied = match bone.limits {
            Some(lim) => lim.clamp(angle_rad),
            None => angle_rad,
        };
        bone.local_angle_rad = applied;
        Ok(applied)
    }

    /// Mengevaluasi posisi dunia seluruh tulang berdasarkan sudut lokal saat ini.
    pub fn forward_kinematics(&self) -> Vec<(BoneId, WorldBonePose)> {
        self.evaluate_fk(false)
    }

    /// Mengevaluasi posisi dunia pose istirahat (semua sudut lokal dianggap nol).
    pub fn rest_poses(&self) -> Vec<(BoneId, WorldBonePose)> {
        self.evaluate_fk(true)
    }

    fn evaluate_fk(&self, use_rest_only: bool) -> Vec<(BoneId, WorldBonePose)> {
        let mut poses: Vec<(BoneId, WorldBonePose)> = Vec::with_capacity(self.bones.len());
        for bone in &self.bones {
            let (start, parent_angle) = match bone.parent {
                None => (self.origin, 0.0),
                Some(parent_id) => poses
                    .iter()
                    .find(|(id, _)| *id == parent_id)
                    .map(|(_, pose)| (pose.end, pose.world_angle_rad))
                    .unwrap_or((self.origin, 0.0)),
            };
            let local = if use_rest_only {
                0.0
            } else {
                bone.local_angle_rad
            };
            let world_angle_rad = parent_angle + bone.rest_angle_rad + local;
            let end = Point2D::new(
                start.x + bone.length * world_angle_rad.cos(),
                start.y + bone.length * world_angle_rad.sin(),
            );
            poses.push((
                bone.id,
                WorldBonePose {
                    start,
                    end,
                    world_angle_rad,
                },
            ));
        }
        poses
    }
}

/// Menyelesaikan inverse kinematics analitik untuk rantai dua tulang.
pub fn solve_two_bone_ik(
    origin: Point2D,
    target: Point2D,
    len_a: f64,
    len_b: f64,
    bend_positive: bool,
) -> Result<TwoBoneIkResult, RigError> {
    if !origin.is_finite() || !target.is_finite() || !len_a.is_finite() || !len_b.is_finite() {
        return Err(RigError::NonFiniteValue);
    }
    if len_a <= 0.0 || len_b <= 0.0 {
        return Err(RigError::InvalidBoneLength);
    }

    let dx = target.x - origin.x;
    let dy = target.y - origin.y;
    let dist = dx.hypot(dy);
    let max_reach = len_a + len_b;
    let min_reach = (len_a - len_b).abs();

    if dist <= 1e-6 {
        return Ok(TwoBoneIkResult {
            shoulder_world_angle_rad: 0.0,
            elbow_local_angle_rad: PI,
            target_clamped: true,
        });
    }

    let base_angle = dy.atan2(dx);
    if dist >= max_reach {
        return Ok(TwoBoneIkResult {
            shoulder_world_angle_rad: base_angle,
            elbow_local_angle_rad: 0.0,
            target_clamped: dist > max_reach + 1e-6,
        });
    }
    if dist <= min_reach {
        return Ok(TwoBoneIkResult {
            shoulder_world_angle_rad: base_angle,
            elbow_local_angle_rad: PI,
            target_clamped: dist < min_reach - 1e-6,
        });
    }

    let cos_a = ((len_a * len_a + dist * dist - len_b * len_b) / (2.0 * len_a * dist))
        .clamp(-1.0, 1.0);
    let cos_b = ((len_a * len_a + len_b * len_b - dist * dist) / (2.0 * len_a * len_b))
        .clamp(-1.0, 1.0);
    let sign = if bend_positive { 1.0 } else { -1.0 };

    Ok(TwoBoneIkResult {
        shoulder_world_angle_rad: base_angle + sign * cos_a.acos(),
        elbow_local_angle_rad: -sign * (PI - cos_b.acos()),
        target_clamped: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_kinematics_dan_angle_limit() {
        let mut skel = Skeleton2D::new(Point2D::new(0.0, 0.0)).expect("origin valid");
        let lim = AngleLimits::new(-PI / 2.0, PI / 2.0).expect("limit valid");
        let root = skel.add_bone("UpperArm", None, 10.0, 0.0, Some(lim)).expect("bone valid");
        let child = skel.add_bone("ForeArm", Some(root), 5.0, 0.0, None).expect("child valid");

        let applied = skel.set_local_angle(root, PI).expect("clamp berhasil");
        assert!((applied - PI / 2.0).abs() < 1e-6);

        let poses = skel.forward_kinematics();
        let (_, child_pose) = poses.iter().find(|(id, _)| *id == child).expect("pose ada");
        assert!(child_pose.end.x.abs() < 1e-6);
        assert!((child_pose.end.y - 15.0).abs() < 1e-6);
    }

    #[test]
    fn two_bone_ik_mencapai_target_dan_melakukan_clamp() {
        let origin = Point2D::new(0.0, 0.0);
        let ik = solve_two_bone_ik(origin, Point2D::new(5.0, 0.0), 3.0, 4.0, true)
            .expect("ik valid");
        assert!(!ik.target_clamped);

        let elbow = Point2D::new(
            3.0 * ik.shoulder_world_angle_rad.cos(),
            3.0 * ik.shoulder_world_angle_rad.sin(),
        );
        let lower_angle = ik.shoulder_world_angle_rad + ik.elbow_local_angle_rad;
        let hand = Point2D::new(
            elbow.x + 4.0 * lower_angle.cos(),
            elbow.y + 4.0 * lower_angle.sin(),
        );
        assert!((hand.x - 5.0).abs() < 1e-5);
        assert!(hand.y.abs() < 1e-5);

        let far = solve_two_bone_ik(origin, Point2D::new(20.0, 0.0), 3.0, 4.0, true)
            .expect("far ik valid");
        assert!(far.target_clamped);
        assert!(far.elbow_local_angle_rad.abs() < 1e-6);
    }
}
