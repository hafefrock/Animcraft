//! Model deformasi mesh 2D dan Linear Blend Skinning (LBS) untuk Tahap 7.

use crate::rig::{BoneId, WorldBonePose};
use crate::vector::Point2D;

/// Batas pengaruh tulang per vertex untuk efisiensi dan determinisme skinning.
pub const MAX_INFLUENCES_PER_VERTEX: usize = 4;

/// Bobot pengaruh satu tulang pada sebuah vertex mesh.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneWeight {
    pub bone_id: BoneId,
    pub weight: f64,
}

/// Vertex mesh 2D pada pose istirahat beserta UV dan bobot tulang.
#[derive(Debug, Clone, PartialEq)]
pub struct MeshVertex {
    pub position: Point2D,
    pub u: f64,
    pub v: f64,
    pub weights: Vec<BoneWeight>,
}

/// Matriks transformasi afine 2D untuk skinning satu tulang.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneSkinMatrix {
    pub bone_id: BoneId,
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub tx: f64,
    pub ty: f64,
}

impl BoneSkinMatrix {
    /// Membentuk matriks skinning rigid dari perbandingan pose istirahat ke pose aktif.
    pub fn from_rest_and_pose(bone_id: BoneId, rest: WorldBonePose, pose: WorldBonePose) -> Self {
        let delta = pose.world_angle_rad - rest.world_angle_rad;
        let cos = delta.cos();
        let sin = delta.sin();
        let rx = cos * rest.start.x - sin * rest.start.y;
        let ry = sin * rest.start.x + cos * rest.start.y;

        Self {
            bone_id,
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            tx: pose.start.x - rx,
            ty: pose.start.y - ry,
        }
    }

    pub fn transform(self, point: Point2D) -> Point2D {
        Point2D::new(
            self.a * point.x + self.c * point.y + self.tx,
            self.b * point.x + self.d * point.y + self.ty,
        )
    }
}

/// Kesalahan validasi atau deformasi mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshError {
    NonFiniteValue,
    TooManyInfluences,
    NegativeWeight,
    ZeroTotalWeight,
    IndexOutOfBounds,
}

/// Mesh segitiga 2D tervalidasi yang mendukung deformasi Linear Blend Skinning.
#[derive(Debug, Clone, PartialEq)]
pub struct DeformableMesh {
    vertices: Vec<MeshVertex>,
    triangles: Vec<[u32; 3]>,
}

impl DeformableMesh {
    pub fn new(vertices: Vec<MeshVertex>, triangles: Vec<[u32; 3]>) -> Result<Self, MeshError> {
        let mut normalized_vertices = Vec::with_capacity(vertices.len());
        for vertex in vertices {
            if !vertex.position.is_finite() || !vertex.u.is_finite() || !vertex.v.is_finite() {
                return Err(MeshError::NonFiniteValue);
            }
            if vertex.weights.len() > MAX_INFLUENCES_PER_VERTEX {
                return Err(MeshError::TooManyInfluences);
            }

            let mut weights = vertex.weights;
            if !weights.is_empty() {
                let mut sum = 0.0;
                for bw in &weights {
                    if !bw.weight.is_finite() {
                        return Err(MeshError::NonFiniteValue);
                    }
                    if bw.weight < 0.0 {
                        return Err(MeshError::NegativeWeight);
                    }
                    sum += bw.weight;
                }
                if sum <= 1e-12 {
                    return Err(MeshError::ZeroTotalWeight);
                }
                for bw in &mut weights {
                    bw.weight /= sum;
                }
            }

            normalized_vertices.push(MeshVertex {
                position: vertex.position,
                u: vertex.u,
                v: vertex.v,
                weights,
            });
        }

        let vert_count = normalized_vertices.len();
        for tri in &triangles {
            for &idx in tri {
                let Ok(i) = usize::try_from(idx) else {
                    return Err(MeshError::IndexOutOfBounds);
                };
                if i >= vert_count {
                    return Err(MeshError::IndexOutOfBounds);
                }
            }
        }

        Ok(Self {
            vertices: normalized_vertices,
            triangles,
        })
    }

    pub fn vertices(&self) -> &[MeshVertex] {
        &self.vertices
    }

    pub fn triangles(&self) -> &[[u32; 3]] {
        &self.triangles
    }

    /// Menghitung posisi vertex hasil deformasi Linear Blend Skinning.
    pub fn deform(&self, matrices: &[BoneSkinMatrix]) -> Vec<Point2D> {
        let mut result = Vec::with_capacity(self.vertices.len());
        for vertex in &self.vertices {
            if vertex.weights.is_empty() {
                result.push(vertex.position);
                continue;
            }

            let mut out_x = 0.0;
            let mut out_y = 0.0;
            let mut matched_weight = 0.0;

            for bw in &vertex.weights {
                if let Some(mat) = matrices.iter().find(|m| m.bone_id == bw.bone_id) {
                    let pt = mat.transform(vertex.position);
                    out_x += pt.x * bw.weight;
                    out_y += pt.y * bw.weight;
                    matched_weight += bw.weight;
                }
            }

            if matched_weight <= 1e-12 {
                result.push(vertex.position);
            } else {
                result.push(Point2D::new(out_x / matched_weight, out_y / matched_weight));
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn deformasi_lbs_satu_tulang_dan_blend_dua_tulang() {
        let b1 = BoneId::from_raw(1).expect("id 1 valid");
        let b2 = BoneId::from_raw(2).expect("id 2 valid");

        let vertices = vec![
            MeshVertex {
                position: Point2D::new(1.0, 0.0),
                u: 0.0,
                v: 0.0,
                weights: vec![BoneWeight {
                    bone_id: b1,
                    weight: 2.0,
                }],
            },
            MeshVertex {
                position: Point2D::new(0.0, 0.0),
                u: 0.5,
                v: 0.0,
                weights: vec![
                    BoneWeight {
                        bone_id: b1,
                        weight: 1.0,
                    },
                    BoneWeight {
                        bone_id: b2,
                        weight: 1.0,
                    },
                ],
            },
            MeshVertex {
                position: Point2D::new(0.0, 1.0),
                u: 1.0,
                v: 1.0,
                weights: Vec::new(),
            },
        ];

        let mesh = DeformableMesh::new(vertices, vec![[0, 1, 2]]).expect("mesh valid");
        let rest = WorldBonePose {
            start: Point2D::new(0.0, 0.0),
            end: Point2D::new(1.0, 0.0),
            world_angle_rad: 0.0,
        };
        let pose1 = WorldBonePose {
            start: Point2D::new(10.0, 0.0),
            end: Point2D::new(10.0, 1.0),
            world_angle_rad: FRAC_PI_2,
        };
        let pose2 = WorldBonePose {
            start: Point2D::new(20.0, 0.0),
            end: Point2D::new(21.0, 0.0),
            world_angle_rad: 0.0,
        };

        let deformed = mesh.deform(&[
            BoneSkinMatrix::from_rest_and_pose(b1, rest, pose1),
            BoneSkinMatrix::from_rest_and_pose(b2, rest, pose2),
        ]);

        assert!((deformed[0].x - 10.0).abs() < 1e-5);
        assert!((deformed[0].y - 1.0).abs() < 1e-5);
        assert!((deformed[1].x - 15.0).abs() < 1e-5);
        assert!(deformed[1].y.abs() < 1e-5);
        assert!(deformed[2].x.abs() < 1e-5);
        assert!((deformed[2].y - 1.0).abs() < 1e-5);
    }

    #[test]
    fn menolak_indeks_segitiga_dan_pengaruh_berlebih() {
        let vertex = MeshVertex {
            position: Point2D::new(0.0, 0.0),
            u: 0.0,
            v: 0.0,
            weights: Vec::new(),
        };
        assert_eq!(
            DeformableMesh::new(vec![vertex], vec![[0, 1, 0]]),
            Err(MeshError::IndexOutOfBounds)
        );
    }
}
