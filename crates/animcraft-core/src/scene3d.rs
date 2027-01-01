//! Model scene 3D pendukung, kamera, pencahayaan, dan validasi header GLB (Tahap 8–9).
//!
//! Sesuai prinsip 2D-first Animcraft, fitur 3D berperan sebagai latar, properti,
//! kamera, dan lingkungan pendukung produksi animasi 2D.

use std::ops::{Add, Sub};

use crate::raster::Rgba8;

/// Penanda awal file biner glTF 2.0 (`"glTF"` dalam little-endian).
pub const GLB_MAGIC: u32 = 0x4654_6C67;

/// Versi container GLB yang didukung oleh validator header.
pub const GLB_VERSION_2: u32 = 2;

/// Panjang tetap header GLB dalam byte (`magic` + `version` + `length`).
pub const GLB_HEADER_LEN: usize = 12;

/// Vektor 3D presisi tunggal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const UP: Self = Self::new(0.0, 1.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    pub fn normalized(self) -> Option<Self> {
        let len = self.length();
        if !len.is_finite() || len <= 1e-6 {
            return None;
        }
        Some(Self::new(self.x / len, self.y / len, self.z / len))
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

/// Matriks 4×4 column-major untuk transformasi, view, dan proyeksi 3D.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub const IDENTITY: Self = Self([
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]);

    pub fn is_finite(self) -> bool {
        self.0.iter().all(|v| v.is_finite())
    }

    pub fn translation(tx: f32, ty: f32, tz: f32) -> Self {
        Self([
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, tx, ty, tz, 1.0,
        ])
    }

    pub fn multiply(self, rhs: Self) -> Self {
        let mut out = [0.0f32; 16];
        for col in 0..4 {
            for row in 0..4 {
                let mut sum = 0.0f32;
                for k in 0..4 {
                    sum += self.0[k * 4 + row] * rhs.0[col * 4 + k];
                }
                out[col * 4 + row] = sum;
            }
        }
        Self(out)
    }

    /// Matriks proyeksi perspektif right-handed (kedalaman NDC `[-1, 1]`).
    pub fn perspective(
        fov_y_rad: f32,
        aspect: f32,
        near: f32,
        far: f32,
    ) -> Result<Self, Scene3DError> {
        if !fov_y_rad.is_finite()
            || !aspect.is_finite()
            || !near.is_finite()
            || !far.is_finite()
            || fov_y_rad <= 0.0
            || fov_y_rad >= std::f32::consts::PI
            || aspect <= 0.0
            || near <= 0.0
            || far <= near
        {
            return Err(Scene3DError::InvalidCamera);
        }
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let nf = 1.0 / (near - far);
        Ok(Self([
            f / aspect,
            0.0,
            0.0,
            0.0,
            0.0,
            f,
            0.0,
            0.0,
            0.0,
            0.0,
            (far + near) * nf,
            -1.0,
            0.0,
            0.0,
            (2.0 * far * near) * nf,
            0.0,
        ]))
    }

    /// Matriks view right-handed dari posisi kamera menuju `target`.
    pub fn look_at_rh(eye: Vec3, target: Vec3, up: Vec3) -> Result<Self, Scene3DError> {
        if !eye.is_finite() || !target.is_finite() || !up.is_finite() {
            return Err(Scene3DError::NonFiniteValue);
        }
        let forward = (target - eye).normalized().ok_or(Scene3DError::InvalidCamera)?;
        let right = forward.cross(up).normalized().ok_or(Scene3DError::InvalidCamera)?;
        let true_up = right.cross(forward);

        Ok(Self([
            right.x,
            true_up.x,
            -forward.x,
            0.0,
            right.y,
            true_up.y,
            -forward.y,
            0.0,
            right.z,
            true_up.z,
            -forward.z,
            0.0,
            -right.dot(eye),
            -true_up.dot(eye),
            forward.dot(eye),
            1.0,
        ]))
    }
}

/// Header container biner glTF 2.0 (`.glb`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlbHeader {
    pub version: u32,
    pub total_length: u32,
}

/// Memvalidasi header container `.glb` tanpa melakukan parsing penuh atau alokasi.
pub fn parse_glb_header(bytes: &[u8]) -> Result<GlbHeader, Scene3DError> {
    if bytes.len() < GLB_HEADER_LEN {
        return Err(Scene3DError::TruncatedGlb);
    }
    let magic = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    if magic != GLB_MAGIC {
        return Err(Scene3DError::InvalidGlbMagic);
    }
    let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    if version != GLB_VERSION_2 {
        return Err(Scene3DError::UnsupportedGlbVersion(version));
    }
    let total_length = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]);
    let declared = usize::try_from(total_length).map_err(|_| Scene3DError::InvalidGlbLength)?;
    if declared != bytes.len() {
        return Err(Scene3DError::InvalidGlbLength);
    }
    Ok(GlbHeader {
        version,
        total_length,
    })
}

/// Parameter material PBR dasar untuk objek 3D pendukung.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Material3D {
    pub base_color: Rgba8,
    pub metallic: f32,
    pub roughness: f32,
    pub double_sided: bool,
}

impl Material3D {
    pub fn validate(self) -> Result<(), Scene3DError> {
        if !self.metallic.is_finite()
            || !self.roughness.is_finite()
            || !(0.0..=1.0).contains(&self.metallic)
            || !(0.0..=1.0).contains(&self.roughness)
        {
            return Err(Scene3DError::InvalidMaterial);
        }
        Ok(())
    }
}

/// Mesh segitiga 3D tervalidasi.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh3D {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<[u32; 3]>,
}

impl Mesh3D {
    pub fn new(
        positions: Vec<[f32; 3]>,
        normals: Vec<[f32; 3]>,
        indices: Vec<[u32; 3]>,
    ) -> Result<Self, Scene3DError> {
        if positions.is_empty() || indices.is_empty() {
            return Err(Scene3DError::EmptyMesh);
        }
        if !normals.is_empty() && normals.len() != positions.len() {
            return Err(Scene3DError::AttributeLengthMismatch);
        }
        for pos in &positions {
            if !pos.iter().all(|v| v.is_finite()) {
                return Err(Scene3DError::NonFiniteValue);
            }
        }
        for norm in &normals {
            if !norm.iter().all(|v| v.is_finite()) {
                return Err(Scene3DError::NonFiniteValue);
            }
        }
        let vert_count = positions.len();
        for tri in &indices {
            for &idx in tri {
                let Ok(i) = usize::try_from(idx) else {
                    return Err(Scene3DError::IndexOutOfBounds);
                };
                if i >= vert_count {
                    return Err(Scene3DError::IndexOutOfBounds);
                }
            }
        }
        Ok(Self {
            positions,
            normals,
            indices,
        })
    }

    pub fn positions(&self) -> &[[f32; 3]] {
        &self.positions
    }

    pub fn normals(&self) -> &[[f32; 3]] {
        &self.normals
    }

    pub fn indices(&self) -> &[[u32; 3]] {
        &self.indices
    }
}

/// Kamera perspektif untuk scene 3D pendukung (Tahap 9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y_rad: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera3D {
    pub fn view_matrix(self) -> Result<Mat4, Scene3DError> {
        Mat4::look_at_rh(self.position, self.target, self.up)
    }

    pub fn projection_matrix(self) -> Result<Mat4, Scene3DError> {
        Mat4::perspective(self.fov_y_rad, self.aspect, self.near, self.far)
    }

    pub fn view_projection(self) -> Result<Mat4, Scene3DError> {
        Ok(self.projection_matrix()?.multiply(self.view_matrix()?))
    }
}

/// Sumber pencahayaan dasar scene 3D pendukung (Tahap 9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light3D {
    Ambient {
        color: Rgba8,
        intensity: f32,
    },
    Directional {
        direction: Vec3,
        color: Rgba8,
        intensity: f32,
    },
    Point {
        position: Vec3,
        color: Rgba8,
        intensity: f32,
        range: f32,
    },
}

/// Identitas opaque positif untuk node scene 3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Scene3DNodeId(u64);

impl Scene3DNodeId {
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

/// Satu node dalam hierarki scene 3D.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene3DNode {
    pub id: Scene3DNodeId,
    pub name: String,
    pub parent: Option<Scene3DNodeId>,
    pub local_transform: Mat4,
    pub mesh_index: Option<usize>,
    pub material: Option<Material3D>,
    pub visible: bool,
}

/// Kesalahan validasi atau manipulasi scene 3D.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene3DError {
    NonFiniteValue,
    TruncatedGlb,
    InvalidGlbMagic,
    UnsupportedGlbVersion(u32),
    InvalidGlbLength,
    InvalidMaterial,
    EmptyMesh,
    AttributeLengthMismatch,
    IndexOutOfBounds,
    InvalidCamera,
    NodeNotFound,
    IdExhausted,
}

/// Kontainer scene 3D pendukung produksi animasi 2D.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene3D {
    pub camera: Camera3D,
    pub lights: Vec<Light3D>,
    meshes: Vec<Mesh3D>,
    nodes: Vec<Scene3DNode>,
    next_node_id: u64,
}

impl Scene3D {
    pub fn new(camera: Camera3D) -> Result<Self, Scene3DError> {
        let _ = camera.view_projection()?;
        Ok(Self {
            camera,
            lights: Vec::new(),
            meshes: Vec::new(),
            nodes: Vec::new(),
            next_node_id: 1,
        })
    }

    pub fn meshes(&self) -> &[Mesh3D] {
        &self.meshes
    }

    pub fn nodes(&self) -> &[Scene3DNode] {
        &self.nodes
    }

    pub fn add_mesh(&mut self, mesh: Mesh3D) -> usize {
        let index = self.meshes.len();
        self.meshes.push(mesh);
        index
    }

    pub fn add_node(
        &mut self,
        name: impl Into<String>,
        parent: Option<Scene3DNodeId>,
        local_transform: Mat4,
        mesh_index: Option<usize>,
        material: Option<Material3D>,
    ) -> Result<Scene3DNodeId, Scene3DError> {
        if !local_transform.is_finite() {
            return Err(Scene3DError::NonFiniteValue);
        }
        if let Some(parent_id) = parent {
            if !self.nodes.iter().any(|n| n.id == parent_id) {
                return Err(Scene3DError::NodeNotFound);
            }
        }
        if let Some(idx) = mesh_index {
            if idx >= self.meshes.len() {
                return Err(Scene3DError::IndexOutOfBounds);
            }
        }
        if let Some(mat) = material {
            mat.validate()?;
        }

        let id = Scene3DNodeId(self.next_node_id);
        self.next_node_id = self.next_node_id.checked_add(1).ok_or(Scene3DError::IdExhausted)?;
        self.nodes.push(Scene3DNode {
            id,
            name: name.into(),
            parent,
            local_transform,
            mesh_index,
            material,
            visible: true,
        });
        Ok(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validasi_header_glb_dan_tolak_data_rusak() {
        let mut glb = Vec::new();
        glb.extend_from_slice(&GLB_MAGIC.to_le_bytes());
        glb.extend_from_slice(&GLB_VERSION_2.to_le_bytes());
        glb.extend_from_slice(&12u32.to_le_bytes());
        assert_eq!(
            parse_glb_header(&glb),
            Ok(GlbHeader {
                version: 2,
                total_length: 12
            })
        );

        assert_eq!(parse_glb_header(&[0u8; 4]), Err(Scene3DError::TruncatedGlb));
        glb[0] = b'X';
        assert_eq!(parse_glb_header(&glb), Err(Scene3DError::InvalidGlbMagic));
    }

    #[test]
    fn kamera_dan_matriks_view_projection_valid() {
        let cam = Camera3D {
            position: Vec3::new(0.0, 2.0, 5.0),
            target: Vec3::ZERO,
            up: Vec3::UP,
            fov_y_rad: std::f32::consts::FRAC_PI_3,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 100.0,
        };
        let vp = cam.view_projection().expect("vp valid");
        assert!(vp.is_finite());

        let mut scene = Scene3D::new(cam).expect("scene valid");
        let mesh = Mesh3D::new(
            vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            Vec::new(),
            vec![[0, 1, 2]],
        )
        .expect("mesh valid");
        let idx = scene.add_mesh(mesh);
        let node = scene
            .add_node("BgProp", None, Mat4::IDENTITY, Some(idx), None)
            .expect("node valid");
        assert_eq!(node.get(), 1);
    }
}
