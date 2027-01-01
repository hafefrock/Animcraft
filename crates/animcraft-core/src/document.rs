//! Dokumen raster tingkat aplikasi dengan satu riwayat undo/redo terpadu.

use crate::drawing::{draw_polyline, draw_stroke, Brush, BrushError};
use crate::history::{ProjectCommand, ProjectHistory, ProjectHistoryError};
use crate::raster::{
    LayerCommand, LayerId, LayerStack, LayerStackError, RasterImage, RasterImageError,
};

/// Kesalahan operasi pada dokumen raster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterDocumentError {
    Image(RasterImageError),
    Layer(LayerStackError),
    Brush(BrushError),
    History(ProjectHistoryError),
}

impl From<RasterImageError> for RasterDocumentError {
    fn from(error: RasterImageError) -> Self {
        Self::Image(error)
    }
}

impl From<LayerStackError> for RasterDocumentError {
    fn from(error: LayerStackError) -> Self {
        Self::Layer(error)
    }
}

impl From<BrushError> for RasterDocumentError {
    fn from(error: BrushError) -> Self {
        Self::Brush(error)
    }
}

impl From<ProjectHistoryError> for RasterDocumentError {
    fn from(error: ProjectHistoryError) -> Self {
        Self::History(error)
    }
}

/// Dokumen raster yang mengelola layer, gambar, dan riwayat perubahan bersama.
///
/// Semua mutasi yang ditujukan untuk pengguna melewati metode dokumen ini agar
/// urutan undo/redo stroke dan operasi layer tetap konsisten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterDocument {
    layers: LayerStack,
    history: ProjectHistory,
}

impl RasterDocument {
    pub fn new(width: u32, height: u32, history_capacity: usize) -> Result<Self, RasterImageError> {
        Ok(Self {
            layers: LayerStack::new(width, height)?,
            history: ProjectHistory::new(history_capacity),
        })
    }

    pub const fn width(&self) -> u32 {
        self.layers.width()
    }

    pub const fn height(&self) -> u32 {
        self.layers.height()
    }

    pub fn layers(&self) -> &LayerStack {
        &self.layers
    }

    pub fn layer_count(&self) -> usize {
        self.layers.layers().len()
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    pub fn add_layer(&mut self, name: impl Into<String>) -> Result<LayerId, RasterDocumentError> {
        let command = LayerCommand::add(&mut self.layers, name)?;
        let id = self
            .layers
            .layers()
            .last()
            .expect("layer yang baru ditambahkan tersedia")
            .id();
        self.history.push(ProjectCommand::Layer(command));
        Ok(id)
    }

    pub fn remove_layer(&mut self, id: LayerId) -> Result<(), RasterDocumentError> {
        let command = LayerCommand::remove(&mut self.layers, id)?;
        self.history.push(ProjectCommand::Layer(command));
        Ok(())
    }

    pub fn move_layer(
        &mut self,
        id: LayerId,
        target_index: usize,
    ) -> Result<(), RasterDocumentError> {
        let command = LayerCommand::move_to(&mut self.layers, id, target_index)?;
        self.history.push(ProjectCommand::Layer(command));
        Ok(())
    }

    pub fn rename_layer(
        &mut self,
        id: LayerId,
        name: impl Into<String>,
    ) -> Result<(), RasterDocumentError> {
        let command = LayerCommand::rename(&mut self.layers, id, name)?;
        self.history.push(ProjectCommand::Layer(command));
        Ok(())
    }

    pub fn set_layer_visibility(
        &mut self,
        id: LayerId,
        visible: bool,
    ) -> Result<(), RasterDocumentError> {
        let command = LayerCommand::set_visibility(&mut self.layers, id, visible)?;
        self.history.push(ProjectCommand::Layer(command));
        Ok(())
    }

    pub fn set_layer_opacity(
        &mut self,
        id: LayerId,
        opacity: u8,
    ) -> Result<(), RasterDocumentError> {
        let command = LayerCommand::set_opacity(&mut self.layers, id, opacity)?;
        self.history.push(ProjectCommand::Layer(command));
        Ok(())
    }

    pub fn draw_stroke(
        &mut self,
        id: LayerId,
        brush: Brush,
        from: [f32; 2],
        to: [f32; 2],
    ) -> Result<usize, RasterDocumentError> {
        let layer = self
            .layers
            .layer_mut(id)
            .ok_or(RasterDocumentError::Layer(LayerStackError::InvalidIndex))?;
        let command = draw_stroke(layer.image_mut(), brush, from, to)?;
        let changed = command.changed_pixel_count();
        self.history.push(ProjectCommand::Stroke {
            layer_id: id,
            command,
        });
        Ok(changed)
    }

    pub fn draw_polyline(
        &mut self,
        id: LayerId,
        brush: Brush,
        points: &[[f32; 2]],
    ) -> Result<usize, RasterDocumentError> {
        let layer = self
            .layers
            .layer_mut(id)
            .ok_or(RasterDocumentError::Layer(LayerStackError::InvalidIndex))?;
        let command = draw_polyline(layer.image_mut(), brush, points)?;
        let changed = command.changed_pixel_count();
        self.history.push(ProjectCommand::Stroke {
            layer_id: id,
            command,
        });
        Ok(changed)
    }

    pub fn undo(&mut self) -> Result<bool, RasterDocumentError> {
        Ok(self.history.undo(&mut self.layers)?)
    }

    pub fn redo(&mut self) -> Result<bool, RasterDocumentError> {
        Ok(self.history.redo(&mut self.layers)?)
    }

    pub fn composite(&self) -> Result<RasterImage, RasterDocumentError> {
        Ok(self.layers.try_composite()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drawing::Brush;
    use crate::raster::Rgba8;

    #[test]
    fn dokumen_mencatat_stroke_dan_layer_dalam_urutan_undo_global() {
        let mut document = RasterDocument::new(8, 8, 16).expect("dokumen valid");
        let layer = document.add_layer("Ink").expect("layer valid");
        let brush = Brush::new(1, Rgba8::rgba(255, 0, 0, 255)).expect("brush valid");

        assert_eq!(
            document
                .draw_stroke(layer, brush, [2.0, 3.0], [2.0, 3.0])
                .expect("stroke valid"),
            1
        );
        document
            .rename_layer(layer, "Line Art")
            .expect("rename valid");

        assert!(document.undo().expect("undo rename"));
        assert_eq!(
            document.layers().layer(layer).expect("layer ada").name(),
            "Ink"
        );
        assert!(document.undo().expect("undo stroke"));
        assert_eq!(
            document
                .layers()
                .layer(layer)
                .expect("layer ada")
                .image()
                .pixel(2, 3),
            Ok(Rgba8::TRANSPARENT)
        );
        assert!(document.undo().expect("undo add"));
        assert_eq!(document.layer_count(), 0);

        assert!(document.redo().expect("redo add"));
        assert!(document.redo().expect("redo stroke"));
        assert!(document.redo().expect("redo rename"));
        assert_eq!(
            document.layers().layer(layer).expect("layer ada").name(),
            "Line Art"
        );
    }

    #[test]
    fn operasi_baru_membuang_cabang_redo_di_seluruh_dokumen() {
        let mut document = RasterDocument::new(4, 4, 8).expect("dokumen valid");
        let first = document.add_layer("First").expect("layer valid");
        assert!(document.undo().expect("undo add"));
        let second = document.add_layer("Second").expect("layer valid");

        assert!(!document.can_redo());
        assert!(document.layers().layer(first).is_none());
        assert_eq!(
            document.layers().layer(second).expect("layer ada").name(),
            "Second"
        );
    }

    #[test]
    fn komposit_dokumen_menghormati_visibility_dan_opacity() {
        let mut document = RasterDocument::new(1, 1, 8).expect("dokumen valid");
        let layer = document.add_layer("Paint").expect("layer valid");
        let brush = Brush::new(1, Rgba8::rgba(200, 40, 20, 255)).expect("brush valid");
        document
            .draw_stroke(layer, brush, [0.0, 0.0], [0.0, 0.0])
            .expect("stroke valid");
        document
            .set_layer_opacity(layer, 128)
            .expect("opacity valid");

        assert_eq!(
            document.composite().expect("composite valid").pixel(0, 0),
            Ok(Rgba8::rgba(200, 40, 20, 128))
        );
        document
            .set_layer_visibility(layer, false)
            .expect("visibility valid");
        assert_eq!(
            document.composite().expect("composite valid").pixel(0, 0),
            Ok(Rgba8::TRANSPARENT)
        );
    }

    #[test]
    fn satu_polyline_menjadi_satu_langkah_undo_dan_redo() {
        let mut document = RasterDocument::new(16, 4, 8).expect("dokumen valid");
        let layer = document.add_layer("Ink").expect("layer valid");
        let brush = Brush::new(1, Rgba8::rgba(220, 30, 40, 255)).expect("brush valid");
        document
            .draw_polyline(layer, brush, &[[1.0, 1.0], [5.0, 1.0], [5.0, 3.0]])
            .expect("polyline valid");
        assert_eq!(document.history_len(), 2);
        assert!(document.undo().expect("undo polyline"));
        let image = document.layers().layer(layer).expect("layer ada").image();
        assert_eq!(image.pixel(1, 1), Ok(Rgba8::TRANSPARENT));
        assert_eq!(image.pixel(5, 3), Ok(Rgba8::TRANSPARENT));
        assert!(document.redo().expect("redo polyline"));
        let image = document.layers().layer(layer).expect("layer ada").image();
        assert_eq!(image.pixel(1, 1), Ok(Rgba8::rgba(220, 30, 40, 255)));
        assert_eq!(image.pixel(5, 3), Ok(Rgba8::rgba(220, 30, 40, 255)));
    }

    #[test]
    fn menolak_stroke_ke_layer_yang_tidak_ada() {
        let mut document = RasterDocument::new(2, 2, 4).expect("dokumen valid");
        let layer = document.add_layer("Temporary").expect("layer valid");
        document.remove_layer(layer).expect("remove valid");
        let brush = Brush::new(1, Rgba8::rgba(0, 0, 0, 255)).expect("brush valid");
        assert_eq!(
            document.draw_stroke(layer, brush, [0.0, 0.0], [0.0, 0.0]),
            Err(RasterDocumentError::Layer(LayerStackError::InvalidIndex))
        );
    }
}
