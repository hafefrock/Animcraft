//! Kompositor hybrid 2D/3D dan mode blending piksel (Tahap 10).
//!
//! Menggabungkan pass gambar raster 2D, render vektor, hasil render 3D, maupun
//! node efek dalam urutan tumpukan dari bawah ke atas secara deterministik.

use crate::raster::{RasterImage, RasterImageError, Rgba8};

/// Mode blending standar untuk penggabungan layer dan pass kompositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Add,
    Darken,
    Lighten,
}

/// Jenis sumber konten pada satu pass kompositor hybrid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositorPassKind {
    Raster2D,
    Vector2D,
    Scene3D,
    Effect,
}

/// Identitas opaque positif untuk satu pass kompositor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CompositorPassId(u64);

impl CompositorPassId {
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

/// Metadata satu pass dalam tumpukan kompositor hybrid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositorPass {
    pub id: CompositorPassId,
    pub name: String,
    pub kind: CompositorPassKind,
    pub visible: bool,
    pub opacity: u8,
    pub blend_mode: BlendMode,
}

/// Kesalahan operasi kompositor hybrid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompositorError {
    ZeroDimension,
    DimensionMismatch,
    PassNotFound,
    InvalidIndex,
    IdExhausted,
    Image(RasterImageError),
}

impl From<RasterImageError> for CompositorError {
    fn from(error: RasterImageError) -> Self {
        Self::Image(error)
    }
}

/// Tumpukan pass kompositor hybrid 2D + 3D (indeks 0 adalah paling bawah).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HybridCompositor {
    width: u32,
    height: u32,
    passes: Vec<CompositorPass>,
    next_id: u64,
}

impl HybridCompositor {
    pub fn new(width: u32, height: u32) -> Result<Self, CompositorError> {
        if width == 0 || height == 0 {
            return Err(CompositorError::ZeroDimension);
        }
        Ok(Self {
            width,
            height,
            passes: Vec::new(),
            next_id: 1,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn passes(&self) -> &[CompositorPass] {
        &self.passes
    }

    pub fn add_pass(
        &mut self,
        name: impl Into<String>,
        kind: CompositorPassKind,
        blend_mode: BlendMode,
        opacity: u8,
    ) -> Result<CompositorPassId, CompositorError> {
        let id = CompositorPassId(self.next_id);
        self.next_id = self.next_id.checked_add(1).ok_or(CompositorError::IdExhausted)?;
        self.passes.push(CompositorPass {
            id,
            name: name.into(),
            kind,
            visible: true,
            opacity,
            blend_mode,
        });
        Ok(id)
    }

    pub fn move_pass(
        &mut self,
        id: CompositorPassId,
        target_index: usize,
    ) -> Result<(), CompositorError> {
        if target_index >= self.passes.len() {
            return Err(CompositorError::InvalidIndex);
        }
        let current = self
            .passes
            .iter()
            .position(|p| p.id == id)
            .ok_or(CompositorError::PassNotFound)?;
        let pass = self.passes.remove(current);
        self.passes.insert(target_index, pass);
        Ok(())
    }

    pub fn remove_pass(&mut self, id: CompositorPassId) -> Option<CompositorPass> {
        let index = self.passes.iter().position(|p| p.id == id)?;
        Some(self.passes.remove(index))
    }
}

/// Menggabungkan satu piksel sumber di atas piksel tujuan dengan mode blend dan opacity.
pub fn blend_pixel(src: Rgba8, dst: Rgba8, mode: BlendMode, opacity: u8) -> Rgba8 {
    let eff_src_a = ((u16::from(src.a) * u16::from(opacity) + 127) / 255) as u8;
    if eff_src_a == 0 {
        return dst;
    }

    let br = blend_channel(src.r, dst.r, mode);
    let bg = blend_channel(src.g, dst.g, mode);
    let bb = blend_channel(src.b, dst.b, mode);

    let sa = u32::from(eff_src_a);
    let da = u32::from(dst.a);
    let inv_sa = 255 - sa;

    let out_a = sa + (da * inv_sa + 127) / 255;
    if out_a == 0 {
        return Rgba8::TRANSPARENT;
    }

    // Jika dst transparan, gunakan warna sumber murni; selain itu pakai hasil blend.
    let cr = if da == 0 { src.r } else { br };
    let cg = if da == 0 { src.g } else { bg };
    let cb = if da == 0 { src.b } else { bb };

    let out_r = (u32::from(cr) * sa + u32::from(dst.r) * da * inv_sa / 255 + out_a / 2) / out_a;
    let out_g = (u32::from(cg) * sa + u32::from(dst.g) * da * inv_sa / 255 + out_a / 2) / out_a;
    let out_b = (u32::from(cb) * sa + u32::from(dst.b) * da * inv_sa / 255 + out_a / 2) / out_a;

    Rgba8::rgba(
        out_r.min(255) as u8,
        out_g.min(255) as u8,
        out_b.min(255) as u8,
        out_a.min(255) as u8,
    )
}

fn blend_channel(src: u8, dst: u8, mode: BlendMode) -> u8 {
    let s = u16::from(src);
    let d = u16::from(dst);
    match mode {
        BlendMode::Normal => src,
        BlendMode::Multiply => ((s * d + 127) / 255) as u8,
        BlendMode::Screen => (255 - ((255 - s) * (255 - d) + 127) / 255) as u8,
        BlendMode::Add => (s + d).min(255) as u8,
        BlendMode::Darken => src.min(dst),
        BlendMode::Lighten => src.max(dst),
    }
}

/// Menggabungkan daftar buffer RGBA8 sesuai urutan dari bawah ke atas.
pub fn composite_buffers(
    width: u32,
    height: u32,
    passes: &[(&RasterImage, BlendMode, u8, bool)],
) -> Result<RasterImage, CompositorError> {
    let mut output = RasterImage::new(width, height, Rgba8::TRANSPARENT)?;
    for &(image, mode, opacity, visible) in passes {
        if image.width() != width || image.height() != height {
            return Err(CompositorError::DimensionMismatch);
        }
        if !visible || opacity == 0 {
            continue;
        }
        for y in 0..height {
            for x in 0..width {
                let src = image.pixel(x, y)?;
                if src.a == 0 {
                    continue;
                }
                let dst = output.pixel(x, y)?;
                output.set_pixel(x, y, blend_pixel(src, dst, mode, opacity))?;
            }
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_blend_dan_urutan_kompositor_hybrid() {
        let mut comp = HybridCompositor::new(2, 2).expect("compositor valid");
        let bg3d = comp
            .add_pass("Latar 3D", CompositorPassKind::Scene3D, BlendMode::Normal, 255)
            .expect("bg pass");
        let fg2d = comp
            .add_pass("Karakter 2D", CompositorPassKind::Raster2D, BlendMode::Normal, 255)
            .expect("fg pass");
        comp.move_pass(fg2d, 0).expect("move valid");
        assert_eq!(comp.passes()[0].id, fg2d);
        assert_eq!(comp.passes()[1].id, bg3d);

        let dst = Rgba8::rgba(200, 100, 50, 255);
        let src = Rgba8::rgba(128, 200, 220, 255);

        let mul = blend_pixel(src, dst, BlendMode::Multiply, 255);
        assert_eq!(mul.r, 100);
        let add = blend_pixel(src, dst, BlendMode::Add, 255);
        assert_eq!(add.r, 255);
        let scr = blend_pixel(src, dst, BlendMode::Screen, 255);
        assert!(scr.r > dst.r);
    }

    #[test]
    fn menolak_dimensi_tidak_cocok_pada_komposit() {
        let ok = RasterImage::new(2, 2, Rgba8::rgba(10, 20, 30, 255)).expect("img ok");
        let bad = RasterImage::new(3, 2, Rgba8::rgba(10, 20, 30, 255)).expect("img bad");
        assert_eq!(
            composite_buffers(
                2,
                2,
                &[
                    (&ok, BlendMode::Normal, 255, true),
                    (&bad, BlendMode::Multiply, 255, true),
                ],
            ),
            Err(CompositorError::DimensionMismatch)
        );
    }
}
