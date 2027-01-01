//! Brush raster dasar dan riwayat undo/redo berbasis perubahan piksel.

use std::collections::BTreeMap;

use crate::raster::{RasterImage, RasterImageError, Rgba8};

/// Pengaturan brush bundar dengan diameter dalam piksel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Brush {
    diameter: u32,
    color: Rgba8,
    eraser: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BrushError {
    InvalidDiameter,
    InvalidCoordinates,
    StrokeTooLong,
}

impl Brush {
    /// Membuat brush dengan diameter 1 sampai 512 piksel.
    pub fn new(diameter: u32, color: Rgba8) -> Result<Self, BrushError> {
        if !(1..=512).contains(&diameter) {
            return Err(BrushError::InvalidDiameter);
        }
        Ok(Self {
            diameter,
            color,
            eraser: false,
        })
    }

    pub const fn diameter(self) -> u32 {
        self.diameter
    }

    pub const fn color(self) -> Rgba8 {
        self.color
    }

    /// Membuat penghapus dengan kekuatan penuh.
    pub fn eraser(diameter: u32) -> Result<Self, BrushError> {
        Self::eraser_with_strength(diameter, 255)
    }

    /// Membuat penghapus dengan kekuatan 0–255.
    pub fn eraser_with_strength(diameter: u32, strength: u8) -> Result<Self, BrushError> {
        let mut brush = Self::new(diameter, Rgba8::rgba(0, 0, 0, strength))?;
        brush.eraser = true;
        Ok(brush)
    }

    pub const fn is_eraser(self) -> bool {
        self.eraser
    }
}

/// Satu perubahan piksel yang dapat dibalik.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PixelChange {
    x: u32,
    y: u32,
    before: Rgba8,
    after: Rgba8,
}

/// Satu operasi stroke yang sudah diterapkan ke gambar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StrokeCommand {
    changes: Vec<PixelChange>,
}

impl StrokeCommand {
    pub fn changed_pixel_count(&self) -> usize {
        self.changes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    pub fn undo(&self, image: &mut RasterImage) -> Result<(), RasterImageError> {
        for change in &self.changes {
            image.set_pixel(change.x, change.y, change.before)?;
        }
        Ok(())
    }

    pub fn redo(&self, image: &mut RasterImage) -> Result<(), RasterImageError> {
        for change in &self.changes {
            image.set_pixel(change.x, change.y, change.after)?;
        }
        Ok(())
    }
}

/// Menggambar satu rangkaian titik sebagai satu perintah undo.
pub fn draw_polyline(
    image: &mut RasterImage,
    brush: Brush,
    points: &[[f32; 2]],
) -> Result<StrokeCommand, BrushError> {
    if points.is_empty() {
        return Ok(StrokeCommand::default());
    }
    if points.len() == 1 {
        return draw_stroke(image, brush, points[0], points[0]);
    }

    // Validate the complete gesture before touching the image. Without this
    // preflight, a bad later segment could leave earlier segments painted
    // without returning a StrokeCommand that can be recorded in undo history.
    for point in points {
        if point.iter().any(|value| !value.is_finite()) {
            return Err(BrushError::InvalidCoordinates);
        }
    }
    for pair in points.windows(2) {
        let dx = pair[1][0] - pair[0][0];
        let dy = pair[1][1] - pair[0][1];
        let distance = dx.abs().max(dy.abs());
        if !distance.is_finite() {
            return Err(BrushError::InvalidCoordinates);
        }
        if distance > 1_000_000.0 {
            return Err(BrushError::StrokeTooLong);
        }
    }

    let mut original = BTreeMap::new();
    for pair in points.windows(2) {
        let segment = draw_stroke(image, brush, pair[0], pair[1])?;
        for change in segment.changes {
            original
                .entry((change.x, change.y))
                .and_modify(|entry: &mut (Rgba8, Rgba8)| entry.1 = change.after)
                .or_insert((change.before, change.after));
        }
    }

    let changes = original
        .into_iter()
        .filter_map(|((x, y), (before, after))| {
            (before != after).then_some(PixelChange {
                x,
                y,
                before,
                after,
            })
        })
        .collect();
    Ok(StrokeCommand { changes })
}

/// Menggambar satu garis brush dan mengembalikan perintah undo yang ringkas.
///
/// Koordinat berada pada ruang piksel gambar; (0,0) adalah pusat piksel kiri atas.
/// Garis diinterpolasi agar tidak menghasilkan celah di antara sampel.
pub fn draw_stroke(
    image: &mut RasterImage,
    brush: Brush,
    from: [f32; 2],
    to: [f32; 2],
) -> Result<StrokeCommand, BrushError> {
    if from.iter().chain(to.iter()).any(|value| !value.is_finite()) {
        return Err(BrushError::InvalidCoordinates);
    }

    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let distance = dx.abs().max(dy.abs());
    if !distance.is_finite() || distance > 1_000_000.0 {
        return Err(BrushError::StrokeTooLong);
    }

    let steps = distance.ceil() as u32;
    let sample_end = steps.max(1);
    let mut original = BTreeMap::new();

    // A point stroke must be stamped once, not twice at identical coordinates.
    for step in 0..=if steps == 0 { 0 } else { sample_end } {
        let t = if steps == 0 {
            0.0
        } else {
            step as f32 / steps as f32
        };
        let x = from[0] + dx * t;
        let y = from[1] + dy * t;
        stamp(image, brush, x, y, &mut original)?;
    }

    let mut changes = Vec::with_capacity(original.len());
    for ((x, y), before) in original {
        let after = image
            .pixel(x, y)
            .expect("piksel perubahan berasal dari koordinat valid");
        if before != after {
            changes.push(PixelChange {
                x,
                y,
                before,
                after,
            });
        }
    }

    Ok(StrokeCommand { changes })
}

fn stamp(
    image: &mut RasterImage,
    brush: Brush,
    center_x: f32,
    center_y: f32,
    original: &mut BTreeMap<(u32, u32), Rgba8>,
) -> Result<(), BrushError> {
    let radius = brush.diameter as f32 * 0.5;
    // Koordinat stroke menggunakan pusat piksel integer, sama seperti API pixel().
    let min_x_f = center_x - radius;
    let min_y_f = center_y - radius;
    let max_x_f = center_x + radius;
    let max_y_f = center_y + radius;
    let last_x = image.width().saturating_sub(1) as f32;
    let last_y = image.height().saturating_sub(1) as f32;

    // Reject stamps wholly outside the canvas before converting to unsigned coordinates.
    if max_x_f < 0.0 || max_y_f < 0.0 || min_x_f > last_x || min_y_f > last_y {
        return Ok(());
    }

    let min_x = min_x_f.floor().max(0.0) as u32;
    let min_y = min_y_f.floor().max(0.0) as u32;
    let max_x = max_x_f.ceil().min(last_x) as u32;
    let max_y = max_y_f.ceil().min(last_y) as u32;

    if min_x > max_x || min_y > max_y {
        return Ok(());
    }

    let radius_squared = radius * radius;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let offset_x = x as f32 - center_x;
            let offset_y = y as f32 - center_y;
            if offset_x * offset_x + offset_y * offset_y > radius_squared {
                continue;
            }

            let before = image
                .pixel(x, y)
                .expect("rentang stamp sudah dibatasi ukuran gambar");
            original.entry((x, y)).or_insert(before);
            let after = if brush.eraser {
                erase_destination(before, brush.color.a)
            } else {
                source_over(brush.color, before)
            };
            image
                .set_pixel(x, y, after)
                .expect("rentang stamp sudah dibatasi ukuran gambar");
        }
    }
    Ok(())
}

/// Mengurangi alpha tujuan tanpa mengubah warna yang masih tersisa.
fn erase_destination(destination: Rgba8, strength: u8) -> Rgba8 {
    let alpha = (u16::from(destination.a) * u16::from(255 - strength) + 127) / 255;
    if alpha == 0 {
        Rgba8::TRANSPARENT
    } else {
        Rgba8::rgba(destination.r, destination.g, destination.b, alpha as u8)
    }
}

/// Komposit source-over untuk kanal RGBA8 non-premultiplied.
fn source_over(source: Rgba8, destination: Rgba8) -> Rgba8 {
    let sa = u32::from(source.a);
    let da = u32::from(destination.a);
    let inverse_sa = 255 - sa;
    let out_a = sa + (da * inverse_sa + 127) / 255;
    if out_a == 0 {
        return Rgba8::TRANSPARENT;
    }

    let blend_channel = |src: u8, dst: u8| -> u8 {
        let numerator = u32::from(src) * sa * 255 + u32::from(dst) * da * inverse_sa;
        ((numerator + out_a * 127) / (out_a * 255)).min(255) as u8
    };

    Rgba8::rgba(
        blend_channel(source.r, destination.r),
        blend_channel(source.g, destination.g),
        blend_channel(source.b, destination.b),
        out_a.min(255) as u8,
    )
}

/// Riwayat undo/redo dengan kapasitas maksimum jumlah perintah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoHistory {
    commands: Vec<StrokeCommand>,
    cursor: usize,
    capacity: usize,
}

impl UndoHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            commands: Vec::new(),
            cursor: 0,
            capacity,
        }
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_redo(&self) -> bool {
        self.cursor < self.commands.len()
    }

    /// Mencatat stroke yang sudah diterapkan; cabang redo lama dibuang.
    pub fn push(&mut self, command: StrokeCommand) {
        if command.is_empty() || self.capacity == 0 {
            return;
        }

        self.commands.truncate(self.cursor);
        self.commands.push(command);
        self.cursor = self.commands.len();

        if self.commands.len() > self.capacity {
            let excess = self.commands.len() - self.capacity;
            self.commands.drain(0..excess);
            self.cursor = self.cursor.saturating_sub(excess);
        }
    }

    pub fn undo(&mut self, image: &mut RasterImage) -> Result<bool, RasterImageError> {
        if !self.can_undo() {
            return Ok(false);
        }
        let next_cursor = self.cursor - 1;
        self.commands[next_cursor].undo(image)?;
        self.cursor = next_cursor;
        Ok(true)
    }

    pub fn redo(&mut self, image: &mut RasterImage) -> Result<bool, RasterImageError> {
        if !self.can_redo() {
            return Ok(false);
        }
        self.commands[self.cursor].redo(image)?;
        self.cursor += 1;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn black_brush(diameter: u32) -> Brush {
        Brush::new(diameter, Rgba8::rgba(0, 0, 0, 255)).expect("brush valid")
    }

    #[test]
    fn menggambar_titik_dan_mencatat_perubahan() {
        let mut image = RasterImage::new(8, 8, Rgba8::TRANSPARENT).expect("gambar valid");
        let command =
            draw_stroke(&mut image, black_brush(1), [2.0, 3.0], [2.0, 3.0]).expect("stroke valid");
        assert_eq!(command.changed_pixel_count(), 1);
        assert_eq!(image.pixel(2, 3), Ok(Rgba8::rgba(0, 0, 0, 255)));
    }

    #[test]
    fn polyline_invalid_late_segment_does_not_partially_modify_image() {
        let mut image = RasterImage::new(8, 8, Rgba8::TRANSPARENT).expect("gambar valid");
        let before = image.clone();
        let points = [[1.0, 1.0], [3.0, 1.0], [f32::NAN, 2.0]];
        assert_eq!(
            draw_polyline(&mut image, black_brush(1), &points),
            Err(BrushError::InvalidCoordinates)
        );
        assert_eq!(image, before);
    }

    #[test]
    fn polyline_too_long_late_segment_does_not_partially_modify_image() {
        let mut image = RasterImage::new(8, 8, Rgba8::TRANSPARENT).expect("gambar valid");
        let before = image.clone();
        let points = [[1.0, 1.0], [3.0, 1.0], [1_000_005.0, 1.0]];
        assert_eq!(
            draw_polyline(&mut image, black_brush(1), &points),
            Err(BrushError::StrokeTooLong)
        );
        assert_eq!(image, before);
    }

    #[test]
    fn interpolasi_garis_tidak_meninggalkan_celah() {
        let mut image = RasterImage::new(12, 3, Rgba8::TRANSPARENT).expect("gambar valid");
        draw_stroke(&mut image, black_brush(1), [1.0, 1.0], [10.0, 1.0]).expect("stroke valid");
        for x in 1..=10 {
            assert_eq!(image.pixel(x, 1).expect("koordinat valid").a, 255);
        }
    }

    #[test]
    fn undo_dan_redo_mengembalikan_piksel() {
        let mut image = RasterImage::new(8, 8, Rgba8::TRANSPARENT).expect("gambar valid");
        let mut history = UndoHistory::new(10);
        let command =
            draw_stroke(&mut image, black_brush(3), [3.0, 3.0], [3.0, 3.0]).expect("stroke valid");
        history.push(command);
        assert!(history.undo(&mut image).expect("undo berhasil"));
        assert_eq!(image.pixel(3, 3), Ok(Rgba8::TRANSPARENT));
        assert!(history.redo(&mut image).expect("redo berhasil"));
        assert_eq!(image.pixel(3, 3), Ok(Rgba8::rgba(0, 0, 0, 255)));
    }

    #[test]
    fn stroke_baru_menghapus_cabang_redo() {
        let mut image = RasterImage::new(8, 8, Rgba8::TRANSPARENT).expect("gambar valid");
        let mut history = UndoHistory::new(10);
        let first =
            draw_stroke(&mut image, black_brush(1), [1.0, 1.0], [1.0, 1.0]).expect("stroke valid");
        history.push(first);
        history.undo(&mut image).expect("undo berhasil");
        let second =
            draw_stroke(&mut image, black_brush(1), [5.0, 5.0], [5.0, 5.0]).expect("stroke valid");
        history.push(second);
        assert!(!history.can_redo());
        assert!(history.can_undo());
    }

    #[test]
    fn stroke_di_luar_kanvas_tidak_mengubah_piksel_tepi() {
        let mut image = RasterImage::new(4, 4, Rgba8::TRANSPARENT).expect("gambar valid");
        let command = draw_stroke(&mut image, black_brush(1), [-10.0, 1.0], [-10.0, 2.0])
            .expect("koordinat finite");
        assert!(command.is_empty());
        assert_eq!(image.pixel(0, 1), Ok(Rgba8::TRANSPARENT));
    }

    #[test]
    fn alpha_brush_dikompositkan_source_over() {
        let mut image = RasterImage::new(2, 2, Rgba8::rgba(0, 0, 255, 255)).expect("gambar valid");
        let brush = Brush::new(1, Rgba8::rgba(255, 0, 0, 128)).expect("brush valid");
        draw_stroke(&mut image, brush, [0.0, 0.0], [0.0, 0.0]).expect("stroke valid");
        let result = image.pixel(0, 0).expect("piksel valid");
        assert!(result.r >= 127 && result.r <= 129);
        assert_eq!(result.b, 127);
        assert_eq!(result.a, 255);
    }

    #[test]
    fn eraser_mengurangi_alpha_dan_dapat_di_undo_redo() {
        let mut image =
            RasterImage::new(5, 5, Rgba8::rgba(20, 80, 160, 255)).expect("gambar valid");
        let eraser = Brush::eraser(1).expect("eraser valid");
        assert!(eraser.is_eraser());
        let mut history = UndoHistory::new(4);
        let command =
            draw_stroke(&mut image, eraser, [2.0, 2.0], [2.0, 2.0]).expect("stroke valid");
        history.push(command);
        assert_eq!(image.pixel(2, 2), Ok(Rgba8::TRANSPARENT));
        history.undo(&mut image).expect("undo berhasil");
        assert_eq!(image.pixel(2, 2), Ok(Rgba8::rgba(20, 80, 160, 255)));
        history.redo(&mut image).expect("redo berhasil");
        assert_eq!(image.pixel(2, 2), Ok(Rgba8::TRANSPARENT));
    }

    #[test]
    fn eraser_dengan_kekuatan_parsial_mempertahankan_warna() {
        let mut image =
            RasterImage::new(1, 1, Rgba8::rgba(100, 50, 25, 255)).expect("gambar valid");
        let eraser = Brush::eraser_with_strength(1, 128).expect("eraser valid");
        draw_stroke(&mut image, eraser, [0.0, 0.0], [0.0, 0.0]).expect("stroke valid");
        let pixel = image.pixel(0, 0).expect("piksel valid");
        assert_eq!(pixel, Rgba8::rgba(100, 50, 25, 127));
    }

    #[test]
    fn kapasitas_riwayat_dibatasi() {
        let mut image = RasterImage::new(8, 8, Rgba8::TRANSPARENT).expect("gambar valid");
        let mut history = UndoHistory::new(1);
        for x in [1.0, 3.0] {
            let command =
                draw_stroke(&mut image, black_brush(1), [x, 1.0], [x, 1.0]).expect("stroke valid");
            history.push(command);
        }
        assert_eq!(history.len(), 1);
        history.undo(&mut image).expect("undo berhasil");
        assert_eq!(image.pixel(3, 1), Ok(Rgba8::TRANSPARENT));
        assert_eq!(image.pixel(1, 1), Ok(Rgba8::rgba(0, 0, 0, 255)));
    }

    #[test]
    fn menolak_brush_dan_koordinat_tidak_valid() {
        assert_eq!(
            Brush::new(0, Rgba8::TRANSPARENT),
            Err(BrushError::InvalidDiameter)
        );
        let mut image = RasterImage::new(4, 4, Rgba8::TRANSPARENT).expect("gambar valid");
        assert_eq!(
            draw_stroke(&mut image, black_brush(1), [f32::NAN, 0.0], [1.0, 1.0]),
            Err(BrushError::InvalidCoordinates)
        );
    }
}
