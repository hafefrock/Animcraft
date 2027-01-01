//! Model scene vektor editable dan laporan kompatibilitas SVG untuk Tahap 5.
//!
//! Modul ini mendefinisikan struktur data kanonis tanpa bergantung pada crate
//! XML/SVG eksternal maupun eksekusi skrip SVG.

use crate::keyframe::Transform2D;
use crate::raster::Rgba8;

/// Titik koordinat 2D presisi ganda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

impl Point2D {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Kotak pembatas sejajar sumbu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect2D {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

impl Rect2D {
    pub fn width(self) -> f64 {
        (self.max_x - self.min_x).max(0.0)
    }

    pub fn height(self) -> f64 {
        (self.max_y - self.min_y).max(0.0)
    }
}

/// Perintah path vektor standar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathCommand {
    MoveTo(Point2D),
    LineTo(Point2D),
    QuadTo {
        control: Point2D,
        to: Point2D,
    },
    CubicTo {
        control1: Point2D,
        control2: Point2D,
        to: Point2D,
    },
    Close,
}

/// Gaya ujung garis stroke vektor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineCap {
    Butt,
    Round,
    Square,
}

/// Gaya sambungan sudut stroke vektor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

/// Gaya garis tepi untuk bentuk vektor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrokeStyle {
    pub color: Rgba8,
    pub width: f64,
    pub line_cap: LineCap,
    pub line_join: LineJoin,
}

/// Path vektor tervalidasi.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VectorPath {
    commands: Vec<PathCommand>,
}

impl VectorPath {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn commands(&self) -> &[PathCommand] {
        &self.commands
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn push(&mut self, command: PathCommand) -> Result<(), VectorError> {
        if !command_is_finite(command) {
            return Err(VectorError::NonFiniteCoordinate);
        }
        self.commands.push(command);
        Ok(())
    }

    /// Menghitung kotak pembatas konservatif dari seluruh titik dan control point.
    pub fn control_bounds(&self) -> Option<Rect2D> {
        let mut min_x = f64::INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut has_point = false;

        let mut include = |pt: Point2D| {
            has_point = true;
            if pt.x < min_x {
                min_x = pt.x;
            }
            if pt.y < min_y {
                min_y = pt.y;
            }
            if pt.x > max_x {
                max_x = pt.x;
            }
            if pt.y > max_y {
                max_y = pt.y;
            }
        };

        for cmd in &self.commands {
            match *cmd {
                PathCommand::MoveTo(p) | PathCommand::LineTo(p) => include(p),
                PathCommand::QuadTo { control, to } => {
                    include(control);
                    include(to);
                }
                PathCommand::CubicTo {
                    control1,
                    control2,
                    to,
                } => {
                    include(control1);
                    include(control2);
                    include(to);
                }
                PathCommand::Close => {}
            }
        }

        has_point.then_some(Rect2D {
            min_x,
            min_y,
            max_x,
            max_y,
        })
    }
}

fn command_is_finite(cmd: PathCommand) -> bool {
    match cmd {
        PathCommand::MoveTo(p) | PathCommand::LineTo(p) => p.is_finite(),
        PathCommand::QuadTo { control, to } => control.is_finite() && to.is_finite(),
        PathCommand::CubicTo {
            control1,
            control2,
            to,
        } => control1.is_finite() && control2.is_finite() && to.is_finite(),
        PathCommand::Close => true,
    }
}

/// Bentuk vektor dengan fill dan/atau stroke opsional.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorShape {
    pub path: VectorPath,
    pub fill: Option<Rgba8>,
    pub stroke: Option<StrokeStyle>,
}

/// Identitas opaque positif untuk node vektor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VectorNodeId(u64);

impl VectorNodeId {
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

/// Satu node dalam hierarki scene vektor/SVG yang dapat diedit.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorNode {
    pub id: VectorNodeId,
    pub name: String,
    pub source_svg_id: Option<String>,
    pub parent: Option<VectorNodeId>,
    pub transform: Transform2D,
    pub opacity: f32,
    pub visible: bool,
    pub shape: Option<VectorShape>,
    children: Vec<VectorNodeId>,
}

impl VectorNode {
    pub fn children(&self) -> &[VectorNodeId] {
        &self.children
    }
}

/// Catatan fitur SVG/SMIL/CSS yang tidak didukung saat impor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedFeature {
    pub feature_name: String,
    pub node_ref: Option<String>,
    pub reason: String,
}

/// Laporan eksplisit kompatibilitas saat impor aset vektor/SVG.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompatibilityReport {
    pub imported_nodes: usize,
    pub unsupported: Vec<UnsupportedFeature>,
}

impl CompatibilityReport {
    pub fn record_unsupported(
        &mut self,
        feature_name: impl Into<String>,
        node_ref: Option<String>,
        reason: impl Into<String>,
    ) {
        self.unsupported.push(UnsupportedFeature {
            feature_name: feature_name.into(),
            node_ref,
            reason: reason.into(),
        });
    }

    pub fn is_lossless(&self) -> bool {
        self.unsupported.is_empty()
    }
}

/// Kesalahan manipulasi scene vektor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VectorError {
    NonFiniteCoordinate,
    InvalidStrokeWidth,
    InvalidOpacity,
    InvalidTransform,
    NodeNotFound,
    CycleDetected,
    IdExhausted,
}

/// Dokumen hierarki vektor/SVG editable.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorDocument {
    width: f64,
    height: f64,
    nodes: Vec<VectorNode>,
    next_id: u64,
}

impl VectorDocument {
    pub fn new(width: f64, height: f64) -> Result<Self, VectorError> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Err(VectorError::NonFiniteCoordinate);
        }
        Ok(Self {
            width,
            height,
            nodes: Vec::new(),
            next_id: 1,
        })
    }

    pub const fn width(&self) -> f64 {
        self.width
    }

    pub const fn height(&self) -> f64 {
        self.height
    }

    pub fn nodes(&self) -> &[VectorNode] {
        &self.nodes
    }

    pub fn node(&self, id: VectorNodeId) -> Option<&VectorNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    pub fn add_node(
        &mut self,
        name: impl Into<String>,
        source_svg_id: Option<String>,
        parent: Option<VectorNodeId>,
        transform: Transform2D,
        shape: Option<VectorShape>,
    ) -> Result<VectorNodeId, VectorError> {
        if !transform.is_finite() {
            return Err(VectorError::InvalidTransform);
        }
        if let Some(ref s) = shape {
            if let Some(ref stroke) = s.stroke {
                if !stroke.width.is_finite() || stroke.width < 0.0 {
                    return Err(VectorError::InvalidStrokeWidth);
                }
            }
        }
        if let Some(parent_id) = parent {
            if !self.nodes.iter().any(|n| n.id == parent_id) {
                return Err(VectorError::NodeNotFound);
            }
        }

        let id = VectorNodeId(self.next_id);
        self.next_id = self.next_id.checked_add(1).ok_or(VectorError::IdExhausted)?;

        self.nodes.push(VectorNode {
            id,
            name: name.into(),
            source_svg_id,
            parent,
            transform,
            opacity: 1.0,
            visible: true,
            shape,
            children: Vec::new(),
        });

        if let Some(parent_id) = parent {
            if let Some(parent_node) = self.nodes.iter_mut().find(|n| n.id == parent_id) {
                parent_node.children.push(id);
            }
        }

        Ok(id)
    }

    /// Memindahkan node ke parent baru sambil mencegah siklus hierarki.
    pub fn reparent(
        &mut self,
        node_id: VectorNodeId,
        new_parent: Option<VectorNodeId>,
    ) -> Result<(), VectorError> {
        if !self.nodes.iter().any(|n| n.id == node_id) {
            return Err(VectorError::NodeNotFound);
        }
        if let Some(parent_id) = new_parent {
            if parent_id == node_id || self.is_ancestor(node_id, parent_id) {
                return Err(VectorError::CycleDetected);
            }
            if !self.nodes.iter().any(|n| n.id == parent_id) {
                return Err(VectorError::NodeNotFound);
            }
        }

        let old_parent = self.node(node_id).and_then(|n| n.parent);
        if let Some(old_id) = old_parent {
            if let Some(old_node) = self.nodes.iter_mut().find(|n| n.id == old_id) {
                old_node.children.retain(|child| *child != node_id);
            }
        }
        if let Some(node) = self.nodes.iter_mut().find(|n| n.id == node_id) {
            node.parent = new_parent;
        }
        if let Some(parent_id) = new_parent {
            if let Some(parent_node) = self.nodes.iter_mut().find(|n| n.id == parent_id) {
                parent_node.children.push(node_id);
            }
        }
        Ok(())
    }

    pub fn set_opacity(&mut self, node_id: VectorNodeId, opacity: f32) -> Result<(), VectorError> {
        if !opacity.is_finite() || !(0.0..=1.0).contains(&opacity) {
            return Err(VectorError::InvalidOpacity);
        }
        let node = self
            .nodes
            .iter_mut()
            .find(|n| n.id == node_id)
            .ok_or(VectorError::NodeNotFound)?;
        node.opacity = opacity;
        Ok(())
    }

    fn is_ancestor(&self, possible_ancestor: VectorNodeId, start: VectorNodeId) -> bool {
        let mut current = self.node(start).and_then(|n| n.parent);
        while let Some(id) = current {
            if id == possible_ancestor {
                return true;
            }
            current = self.node(id).and_then(|n| n.parent);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_dan_control_bounds_tervalidasi() {
        let mut path = VectorPath::new();
        path.push(PathCommand::MoveTo(Point2D::new(0.0, 0.0)))
            .expect("move valid");
        path.push(PathCommand::LineTo(Point2D::new(100.0, 40.0)))
            .expect("line valid");
        path.push(PathCommand::Close).expect("close valid");

        let bounds = path.control_bounds().expect("bounds ada");
        assert!((bounds.width() - 100.0).abs() < 1e-6);
        assert!((bounds.height() - 40.0).abs() < 1e-6);

        assert_eq!(
            path.push(PathCommand::LineTo(Point2D::new(f64::INFINITY, 0.0))),
            Err(VectorError::NonFiniteCoordinate)
        );
    }

    #[test]
    fn hierarki_vector_mencegah_siklus_dan_mencatat_fitur_tidak_didukung() {
        let mut doc = VectorDocument::new(1920.0, 1080.0).expect("dokumen valid");
        let root = doc
            .add_node(
                "Karakter",
                Some("char_root".to_string()),
                None,
                Transform2D::IDENTITY,
                None,
            )
            .expect("root valid");
        let child = doc
            .add_node(
                "Lengan",
                Some("arm_left".to_string()),
                Some(root),
                Transform2D::IDENTITY,
                None,
            )
            .expect("child valid");

        assert_eq!(doc.reparent(root, Some(child)), Err(VectorError::CycleDetected));

        let mut report = CompatibilityReport {
            imported_nodes: doc.nodes().len(),
            unsupported: Vec::new(),
        };
        assert!(report.is_lossless());
        report.record_unsupported(
            "feGaussianBlur",
            Some("shadow".to_string()),
            "Filter SVG belum didukung pada model Tahap 5",
        );
        assert!(!report.is_lossless());
    }
}
