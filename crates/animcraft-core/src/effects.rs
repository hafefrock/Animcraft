//! Graf node efek visual 2D dan pemrosesan piksel deterministik (Tahap 11).

use crate::raster::{RasterImage, RasterImageError, Rgba8};

/// Identitas opaque positif untuk satu node efek.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EffectNodeId(u64);

impl EffectNodeId {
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

/// Jenis efek visual 2D dasar yang dieksekusi di CPU untuk uji dan fallback.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EffectKind {
    Brightness { delta: f32 },
    Contrast { factor: f32 },
    Grayscale,
    Invert,
    Tint { color: Rgba8, strength: f32 },
    BoxBlur { radius: u8 },
}

impl EffectKind {
    pub fn validate(self) -> Result<(), EffectError> {
        match self {
            Self::Brightness { delta } => {
                if !delta.is_finite() || !(-1.0..=1.0).contains(&delta) {
                    return Err(EffectError::InvalidParameter);
                }
            }
            Self::Contrast { factor } => {
                if !factor.is_finite() || factor < 0.0 {
                    return Err(EffectError::InvalidParameter);
                }
            }
            Self::Tint { strength, .. } => {
                if !strength.is_finite() || !(0.0..=1.0).contains(&strength) {
                    return Err(EffectError::InvalidParameter);
                }
            }
            Self::Grayscale | Self::Invert | Self::BoxBlur { .. } => {}
        }
        Ok(())
    }
}

/// Satu node dalam graf efek kompositing (DAG).
#[derive(Debug, Clone, PartialEq)]
pub struct EffectNode {
    pub id: EffectNodeId,
    pub name: String,
    pub kind: EffectKind,
    pub inputs: Vec<EffectNodeId>,
    pub enabled: bool,
}

/// Kesalahan validasi atau evaluasi graf efek.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectError {
    InvalidParameter,
    NodeNotFound,
    CycleDetected,
    IdExhausted,
    Image(RasterImageError),
}

impl From<RasterImageError> for EffectError {
    fn from(error: RasterImageError) -> Self {
        Self::Image(error)
    }
}

/// Graf node efek terarah asiklik (DAG).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EffectGraph {
    nodes: Vec<EffectNode>,
    next_id: u64,
}

impl EffectGraph {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            next_id: 1,
        }
    }

    pub fn nodes(&self) -> &[EffectNode] {
        &self.nodes
    }

    pub fn add_node(
        &mut self,
        name: impl Into<String>,
        kind: EffectKind,
        inputs: Vec<EffectNodeId>,
    ) -> Result<EffectNodeId, EffectError> {
        kind.validate()?;
        for &inp in &inputs {
            if !self.nodes.iter().any(|n| n.id == inp) {
                return Err(EffectError::NodeNotFound);
            }
        }
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let id = EffectNodeId(self.next_id);
        self.next_id = self.next_id.checked_add(1).ok_or(EffectError::IdExhausted)?;
        self.nodes.push(EffectNode {
            id,
            name: name.into(),
            kind,
            inputs,
            enabled: true,
        });
        Ok(id)
    }

    /// Menghubungkan input ke sebuah node sambil mencegah siklus DAG.
    pub fn connect(
        &mut self,
        node_id: EffectNodeId,
        input_id: EffectNodeId,
    ) -> Result<(), EffectError> {
        if !self.nodes.iter().any(|n| n.id == node_id)
            || !self.nodes.iter().any(|n| n.id == input_id)
        {
            return Err(EffectError::NodeNotFound);
        }
        if node_id == input_id || self.reaches(input_id, node_id) {
            return Err(EffectError::CycleDetected);
        }
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id == node_id) {
            if !node.inputs.contains(&input_id) {
                node.inputs.push(input_id);
            }
        }
        Ok(())
    }

    /// Mengembalikan urutan evaluasi topologis seluruh node (input selalu sebelum output).
    pub fn topological_order(&self) -> Result<Vec<EffectNodeId>, EffectError> {
        let mut state: Vec<(EffectNodeId, u8)> = self.nodes.iter().map(|n| (n.id, 0)).collect();
        let mut order = Vec::with_capacity(self.nodes.len());

        for node in &self.nodes {
            self.visit(node.id, &mut state, &mut order)?;
        }
        Ok(order)
    }

    fn visit(
        &self,
        id: EffectNodeId,
        state: &mut Vec<(EffectNodeId, u8)>,
        order: &mut Vec<EffectNodeId>,
    ) -> Result<(), EffectError> {
        let mark = state
            .iter()
            .find(|(nid, _)| *nid == id)
            .map(|(_, s)| *s)
            .ok_or(EffectError::NodeNotFound)?;
        if mark == 2 {
            return Ok(());
        }
        if mark == 1 {
            return Err(EffectError::CycleDetected);
        }
        if let Some(entry) = state.iter_mut().find(|(nid, _)| *nid == id) {
            entry.1 = 1;
        }
        if let Some(node) = self.nodes.iter().find(|n| n.id == id) {
            for &inp in &node.inputs {
                self.visit(inp, state, order)?;
            }
        }
        if let Some(entry) = state.iter_mut().find(|(nid, _)| *nid == id) {
            entry.1 = 2;
        }
        order.push(id);
        Ok(())
    }

    fn reaches(&self, start: EffectNodeId, target: EffectNodeId) -> bool {
        let mut stack = vec![start];
        let mut visited = Vec::new();
        while let Some(current) = stack.pop() {
            if current == target {
                return true;
            }
            if visited.contains(&current) {
                continue;
            }
            visited.push(current);
            if let Some(node) = self.nodes.iter().find(|n| n.id == current) {
                for &inp in &node.inputs {
                    stack.push(inp);
                }
            }
        }
        false
    }
}

/// Menerapkan satu efek visual 2D ke salinan `RasterImage`.
pub fn apply_effect(input: &RasterImage, kind: EffectKind) -> Result<RasterImage, EffectError> {
    kind.validate()?;
    let width = input.width();
    let height = input.height();
    let mut output = RasterImage::new(width, height, Rgba8::TRANSPARENT)?;

    if let EffectKind::BoxBlur { radius } = kind {
        let r = i64::from(radius);
        for y in 0..height {
            for x in 0..width {
                if r == 0 {
                    output.set_pixel(x, y, input.pixel(x, y)?)?;
                    continue;
                }
                let mut sum_r = 0u32;
                let mut sum_g = 0u32;
                let mut sum_b = 0u32;
                let mut sum_a = 0u32;
                let mut count = 0u32;

                let min_y = (i64::from(y) - r).max(0) as u32;
                let max_y = (i64::from(y) + r).min(i64::from(height) - 1) as u32;
                let min_x = (i64::from(x) - r).max(0) as u32;
                let max_x = (i64::from(x) + r).min(i64::from(width) - 1) as u32;

                for sy in min_y..=max_y {
                    for sx in min_x..=max_x {
                        let px = input.pixel(sx, sy)?;
                        sum_r += u32::from(px.r);
                        sum_g += u32::from(px.g);
                        sum_b += u32::from(px.b);
                        sum_a += u32::from(px.a);
                        count += 1;
                    }
                }
                output.set_pixel(
                    x,
                    y,
                    Rgba8::rgba(
                        (sum_r / count) as u8,
                        (sum_g / count) as u8,
                        (sum_b / count) as u8,
                        (sum_a / count) as u8,
                    ),
                )?;
            }
        }
        return Ok(output);
    }

    for y in 0..height {
        for x in 0..width {
            let px = input.pixel(x, y)?;
            let out_px = match kind {
                EffectKind::Brightness { delta } => {
                    let shift = delta * 255.0;
                    Rgba8::rgba(
                        clamp_u8(f32::from(px.r) + shift),
                        clamp_u8(f32::from(px.g) + shift),
                        clamp_u8(f32::from(px.b) + shift),
                        px.a,
                    )
                }
                EffectKind::Contrast { factor } => Rgba8::rgba(
                    clamp_u8((f32::from(px.r) - 127.5) * factor + 127.5),
                    clamp_u8((f32::from(px.g) - 127.5) * factor + 127.5),
                    clamp_u8((f32::from(px.b) - 127.5) * factor + 127.5),
                    px.a,
                ),
                EffectKind::Grayscale => {
                    let luma = 0.299 * f32::from(px.r)
                        + 0.587 * f32::from(px.g)
                        + 0.114 * f32::from(px.b);
                    let gray = clamp_u8(luma);
                    Rgba8::rgba(gray, gray, gray, px.a)
                }
                EffectKind::Invert => Rgba8::rgba(255 - px.r, 255 - px.g, 255 - px.b, px.a),
                EffectKind::Tint { color, strength } => Rgba8::rgba(
                    clamp_u8(f32::from(px.r) * (1.0 - strength) + f32::from(color.r) * strength),
                    clamp_u8(f32::from(px.g) * (1.0 - strength) + f32::from(color.g) * strength),
                    clamp_u8(f32::from(px.b) * (1.0 - strength) + f32::from(color.b) * strength),
                    px.a,
                ),
                EffectKind::BoxBlur { .. } => px,
            };
            output.set_pixel(x, y, out_px)?;
        }
    }
    Ok(output)
}

fn clamp_u8(value: f32) -> u8 {
    value.round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graf_efek_menolak_siklus_dan_mengurutkan_topologis() {
        let mut graph = EffectGraph::new();
        let a = graph
            .add_node("Bright", EffectKind::Brightness { delta: 0.1 }, Vec::new())
            .expect("node a");
        let b = graph
            .add_node("Blur", EffectKind::BoxBlur { radius: 1 }, vec![a])
            .expect("node b");
        assert_eq!(graph.connect(a, b), Err(EffectError::CycleDetected));

        let order = graph.topological_order().expect("order valid");
        assert_eq!(order, vec![a, b]);
    }

    #[test]
    fn efek_invert_grayscale_dan_blur_mengubah_piksel() {
        let mut img = RasterImage::new(3, 1, Rgba8::rgba(0, 0, 0, 255)).expect("img valid");
        img.set_pixel(1, 0, Rgba8::rgba(255, 0, 0, 255)).expect("set px");

        let inv = apply_effect(&img, EffectKind::Invert).expect("invert ok");
        assert_eq!(inv.pixel(0, 0), Ok(Rgba8::rgba(255, 255, 255, 255)));

        let gray = apply_effect(&img, EffectKind::Grayscale).expect("gray ok");
        let px = gray.pixel(1, 0).expect("px ok");
        assert_eq!(px.r, px.g);
        assert_eq!(px.g, px.b);

        let blurred = apply_effect(&img, EffectKind::BoxBlur { radius: 1 }).expect("blur ok");
        assert!(blurred.pixel(0, 0).expect("p0").r > 0);
    }
}
