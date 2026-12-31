//! Model gambar raster RGBA8 dan susunan layer 2D yang independen dari platform.

/// Satu piksel dalam urutan kanal merah, hijau, biru, alfa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Kesalahan saat membuat atau mengakses gambar raster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RasterImageError {
    ZeroDimension,
    SizeOverflow,
    PixelOutOfBounds,
    BufferLengthMismatch,
    AllocationFailed,
}

/// Buffer gambar RGBA8 dengan baris disimpan dari atas ke bawah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RasterImage {
    pub fn new(width: u32, height: u32, fill: Rgba8) -> Result<Self, RasterImageError> {
        if width == 0 || height == 0 {
            return Err(RasterImageError::ZeroDimension);
        }

        let byte_len = Self::expected_byte_len(width, height)?;
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(byte_len)
            .map_err(|_| RasterImageError::AllocationFailed)?;
        pixels.resize(byte_len, 0);
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[fill.r, fill.g, fill.b, fill.a]);
        }

        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn from_rgba8(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, RasterImageError> {
        let expected = Self::expected_byte_len(width, height)?;
        if pixels.len() != expected {
            return Err(RasterImageError::BufferLengthMismatch);
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    fn expected_byte_len(width: u32, height: u32) -> Result<usize, RasterImageError> {
        if width == 0 || height == 0 {
            return Err(RasterImageError::ZeroDimension);
        }
        usize::try_from(width)
            .ok()
            .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
            .and_then(|count| count.checked_mul(4))
            .ok_or(RasterImageError::SizeOverflow)
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }

    pub fn pixel(&self, x: u32, y: u32) -> Result<Rgba8, RasterImageError> {
        let offset = self.pixel_offset(x, y)?;
        Ok(Rgba8::rgba(
            self.pixels[offset],
            self.pixels[offset + 1],
            self.pixels[offset + 2],
            self.pixels[offset + 3],
        ))
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Rgba8) -> Result<(), RasterImageError> {
        let offset = self.pixel_offset(x, y)?;
        self.pixels[offset..offset + 4].copy_from_slice(&[color.r, color.g, color.b, color.a]);
        Ok(())
    }

    fn pixel_offset(&self, x: u32, y: u32) -> Result<usize, RasterImageError> {
        if x >= self.width || y >= self.height {
            return Err(RasterImageError::PixelOutOfBounds);
        }
        let row = usize::try_from(y).map_err(|_| RasterImageError::SizeOverflow)?;
        let column = usize::try_from(x).map_err(|_| RasterImageError::SizeOverflow)?;
        row.checked_mul(self.width as usize)
            .and_then(|index| index.checked_add(column))
            .and_then(|index| index.checked_mul(4))
            .ok_or(RasterImageError::SizeOverflow)
    }
}

/// Identitas stabil layer selama hidupnya di dalam satu LayerStack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayerId(u64);

impl LayerId {
    /// Membuat ID dari nilai opaque yang sebelumnya dikembalikan oleh API.
    /// Nilai nol dicadangkan sebagai handle tidak valid.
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

/// Satu layer raster dengan properti tampilan dan buffer piksel sendiri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterLayer {
    id: LayerId,
    name: String,
    visible: bool,
    opacity: u8,
    image: RasterImage,
}

impl RasterLayer {
    pub const fn id(&self) -> LayerId {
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

    pub const fn opacity(&self) -> u8 {
        self.opacity
    }

    pub fn set_opacity(&mut self, opacity: u8) {
        self.opacity = opacity;
    }

    pub fn image(&self) -> &RasterImage {
        &self.image
    }

    pub fn image_mut(&mut self) -> &mut RasterImage {
        &mut self.image
    }
}

/// Susunan layer raster; indeks nol adalah layer paling bawah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerStack {
    width: u32,
    height: u32,
    layers: Vec<RasterLayer>,
    next_id: u64,
}

/// Kesalahan operasi pada susunan layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerStackError {
    InvalidIndex,
    LayerIdExhausted,
    ImageAllocationFailed,
}

impl LayerStack {
    pub fn new(width: u32, height: u32) -> Result<Self, RasterImageError> {
        // Validasi ukuran sebelum stack dibuat.
        RasterImage::expected_byte_len(width, height)?;
        Ok(Self {
            width,
            height,
            layers: Vec::new(),
            next_id: 1,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub fn layers(&self) -> &[RasterLayer] {
        &self.layers
    }

    pub fn layer(&self, id: LayerId) -> Option<&RasterLayer> {
        self.layers.iter().find(|layer| layer.id == id)
    }

    pub fn layer_mut(&mut self, id: LayerId) -> Option<&mut RasterLayer> {
        self.layers.iter_mut().find(|layer| layer.id == id)
    }

    pub fn add_layer(&mut self, name: impl Into<String>) -> Result<LayerId, LayerStackError> {
        let id = LayerId(self.next_id);
        self.next_id = self
            .next_id
            .checked_add(1)
            .ok_or(LayerStackError::LayerIdExhausted)?;

        let image = RasterImage::new(self.width, self.height, Rgba8::TRANSPARENT)
            .map_err(|_| LayerStackError::ImageAllocationFailed)?;
        self.layers.push(RasterLayer {
            id,
            name: name.into(),
            visible: true,
            opacity: u8::MAX,
            image,
        });
        Ok(id)
    }

    pub fn remove_layer(&mut self, id: LayerId) -> Option<RasterLayer> {
        let index = self.layers.iter().position(|layer| layer.id == id)?;
        Some(self.layers.remove(index))
    }

    pub fn move_layer(&mut self, id: LayerId, target_index: usize) -> Result<(), LayerStackError> {
        if target_index >= self.layers.len() {
            return Err(LayerStackError::InvalidIndex);
        }
        let current_index = self
            .layers
            .iter()
            .position(|layer| layer.id == id)
            .ok_or(LayerStackError::InvalidIndex)?;
        let layer = self.layers.remove(current_index);
        self.layers.insert(target_index, layer);
        Ok(())
    }

    /// Merender seluruh layer menjadi satu gambar RGBA8 dengan alokasi fallible.
    ///
    /// Layer disusun dari indeks 0 (bawah) ke indeks terakhir (atas).
    /// Layer tersembunyi dilewati dan opacity layer diterapkan saat compositing.
    pub fn try_composite(&self) -> Result<RasterImage, RasterImageError> {
        let mut output = RasterImage::new(self.width, self.height, Rgba8::TRANSPARENT)?;

        for layer in &self.layers {
            if !layer.visible || layer.opacity == 0 {
                continue;
            }

            // Iterasi langsung pada buffer RGBA8 menghindari validasi koordinat
            // dan pemanggilan pixel()/set_pixel() untuk setiap piksel.
            for (source, destination) in layer
                .image
                .pixels
                .chunks_exact(4)
                .zip(output.pixels.chunks_exact_mut(4))
            {
                let mut source_pixel = Rgba8::rgba(source[0], source[1], source[2], source[3]);
                if source_pixel.a == 0 {
                    continue;
                }
                source_pixel.a =
                    ((u16::from(source_pixel.a) * u16::from(layer.opacity) + 127) / 255) as u8;
                if source_pixel.a == 0 {
                    continue;
                }

                let destination_pixel = Rgba8::rgba(
                    destination[0],
                    destination[1],
                    destination[2],
                    destination[3],
                );
                let blended = source_over(source_pixel, destination_pixel);
                destination.copy_from_slice(&[blended.r, blended.g, blended.b, blended.a]);
            }
        }

        Ok(output)
    }

    /// Versi kompatibilitas yang mengasumsikan alokasi gambar komposit berhasil.
    ///
    /// Pemanggil yang membutuhkan penanganan kegagalan alokasi harus memakai
    /// metode try_composite.
    pub fn composite(&self) -> RasterImage {
        self.try_composite().expect("alokasi gambar komposit gagal")
    }
}

/// Satu operasi pada struktur atau properti layer yang dapat dibatalkan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerCommand {
    kind: LayerCommandKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LayerCommandKind {
    Added {
        layer: RasterLayer,
        index: usize,
    },
    Removed {
        layer: RasterLayer,
        index: usize,
    },
    Moved {
        id: LayerId,
        from: usize,
        to: usize,
    },
    Renamed {
        id: LayerId,
        before: String,
        after: String,
    },
    Visibility {
        id: LayerId,
        before: bool,
        after: bool,
    },
    Opacity {
        id: LayerId,
        before: u8,
        after: u8,
    },
}

impl LayerCommand {
    /// Menambahkan layer dan menghasilkan perintah yang dapat di-undo.
    pub fn add(stack: &mut LayerStack, name: impl Into<String>) -> Result<Self, LayerStackError> {
        let id = stack.add_layer(name)?;
        let index = stack
            .layers
            .iter()
            .position(|layer| layer.id == id)
            .expect("layer baru harus ada di stack");
        let layer = stack.layers[index].clone();
        Ok(Self {
            kind: LayerCommandKind::Added { layer, index },
        })
    }

    /// Menghapus layer dan menyimpan isinya untuk undo.
    pub fn remove(stack: &mut LayerStack, id: LayerId) -> Result<Self, LayerStackError> {
        let index = stack
            .layers
            .iter()
            .position(|layer| layer.id == id)
            .ok_or(LayerStackError::InvalidIndex)?;
        let layer = stack.layers.remove(index);
        Ok(Self {
            kind: LayerCommandKind::Removed { layer, index },
        })
    }

    pub fn move_to(
        stack: &mut LayerStack,
        id: LayerId,
        target_index: usize,
    ) -> Result<Self, LayerStackError> {
        let from = stack
            .layers
            .iter()
            .position(|layer| layer.id == id)
            .ok_or(LayerStackError::InvalidIndex)?;
        stack.move_layer(id, target_index)?;
        Ok(Self {
            kind: LayerCommandKind::Moved {
                id,
                from,
                to: target_index,
            },
        })
    }

    pub fn rename(
        stack: &mut LayerStack,
        id: LayerId,
        name: impl Into<String>,
    ) -> Result<Self, LayerStackError> {
        let layer = stack.layer_mut(id).ok_or(LayerStackError::InvalidIndex)?;
        let before = layer.name.clone();
        let after = name.into();
        layer.set_name(after.clone());
        Ok(Self {
            kind: LayerCommandKind::Renamed { id, before, after },
        })
    }

    pub fn set_visibility(
        stack: &mut LayerStack,
        id: LayerId,
        visible: bool,
    ) -> Result<Self, LayerStackError> {
        let layer = stack.layer_mut(id).ok_or(LayerStackError::InvalidIndex)?;
        let before = layer.visible;
        layer.set_visible(visible);
        Ok(Self {
            kind: LayerCommandKind::Visibility {
                id,
                before,
                after: visible,
            },
        })
    }

    pub fn set_opacity(
        stack: &mut LayerStack,
        id: LayerId,
        opacity: u8,
    ) -> Result<Self, LayerStackError> {
        let layer = stack.layer_mut(id).ok_or(LayerStackError::InvalidIndex)?;
        let before = layer.opacity;
        layer.set_opacity(opacity);
        Ok(Self {
            kind: LayerCommandKind::Opacity {
                id,
                before,
                after: opacity,
            },
        })
    }

    pub fn undo(&self, stack: &mut LayerStack) -> Result<(), LayerStackError> {
        match &self.kind {
            LayerCommandKind::Added { layer, .. } => {
                stack
                    .remove_layer(layer.id)
                    .ok_or(LayerStackError::InvalidIndex)?;
            }
            LayerCommandKind::Removed { layer, index } => {
                stack.layers.insert(*index, layer.clone());
            }
            LayerCommandKind::Moved { id, from, .. } => stack.move_layer(*id, *from)?,
            LayerCommandKind::Renamed { id, before, .. } => {
                stack
                    .layer_mut(*id)
                    .ok_or(LayerStackError::InvalidIndex)?
                    .set_name(before.clone());
            }
            LayerCommandKind::Visibility { id, before, .. } => {
                stack
                    .layer_mut(*id)
                    .ok_or(LayerStackError::InvalidIndex)?
                    .set_visible(*before);
            }
            LayerCommandKind::Opacity { id, before, .. } => {
                stack
                    .layer_mut(*id)
                    .ok_or(LayerStackError::InvalidIndex)?
                    .set_opacity(*before);
            }
        }
        Ok(())
    }

    pub fn redo(&self, stack: &mut LayerStack) -> Result<(), LayerStackError> {
        match &self.kind {
            LayerCommandKind::Added { layer, index } => {
                stack
                    .layers
                    .insert((*index).min(stack.layers.len()), layer.clone());
            }
            LayerCommandKind::Removed { layer, .. } => {
                stack
                    .remove_layer(layer.id)
                    .ok_or(LayerStackError::InvalidIndex)?;
            }
            LayerCommandKind::Moved { id, to, .. } => stack.move_layer(*id, *to)?,
            LayerCommandKind::Renamed { id, after, .. } => {
                stack
                    .layer_mut(*id)
                    .ok_or(LayerStackError::InvalidIndex)?
                    .set_name(after.clone());
            }
            LayerCommandKind::Visibility { id, after, .. } => {
                stack
                    .layer_mut(*id)
                    .ok_or(LayerStackError::InvalidIndex)?
                    .set_visible(*after);
            }
            LayerCommandKind::Opacity { id, after, .. } => {
                stack
                    .layer_mut(*id)
                    .ok_or(LayerStackError::InvalidIndex)?
                    .set_opacity(*after);
            }
        }
        Ok(())
    }
}

/// Riwayat undo/redo untuk operasi layer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerHistory {
    commands: Vec<LayerCommand>,
    cursor: usize,
    capacity: usize,
}

impl LayerHistory {
    pub fn new(capacity: usize) -> Self {
        Self {
            commands: Vec::new(),
            cursor: 0,
            capacity,
        }
    }

    pub fn can_undo(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_redo(&self) -> bool {
        self.cursor < self.commands.len()
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Mencatat operasi layer yang sudah diterapkan.
    pub fn push(&mut self, command: LayerCommand) {
        if self.capacity == 0 {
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

    pub fn undo(&mut self, stack: &mut LayerStack) -> Result<bool, LayerStackError> {
        if !self.can_undo() {
            return Ok(false);
        }
        self.commands[self.cursor - 1].undo(stack)?;
        self.cursor -= 1;
        Ok(true)
    }

    pub fn redo(&mut self, stack: &mut LayerStack) -> Result<bool, LayerStackError> {
        if !self.can_redo() {
            return Ok(false);
        }
        self.commands[self.cursor].redo(stack)?;
        self.cursor += 1;
        Ok(true)
    }
}

fn source_over(source: Rgba8, destination: Rgba8) -> Rgba8 {
    let source_alpha = u32::from(source.a);
    let destination_alpha = u32::from(destination.a);
    let inverse_source_alpha = 255 - source_alpha;
    let output_alpha = source_alpha + (destination_alpha * inverse_source_alpha + 127) / 255;

    if output_alpha == 0 {
        return Rgba8::TRANSPARENT;
    }

    let channel = |source_channel: u8, destination_channel: u8| -> u8 {
        let numerator = u32::from(source_channel) * source_alpha * 255
            + u32::from(destination_channel) * destination_alpha * inverse_source_alpha;
        ((numerator + output_alpha * 127) / (output_alpha * 255)).min(255) as u8
    };

    Rgba8::rgba(
        channel(source.r, destination.r),
        channel(source.g, destination.g),
        channel(source.b, destination.b),
        output_alpha.min(255) as u8,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn membuat_gambar_rgba8_transparan() {
        let image = RasterImage::new(2, 2, Rgba8::TRANSPARENT).expect("gambar valid");
        assert_eq!(image.width(), 2);
        assert_eq!(image.height(), 2);
        assert_eq!(image.pixels().len(), 16);
        assert_eq!(image.pixel(1, 1), Ok(Rgba8::TRANSPARENT));
    }

    #[test]
    fn membaca_dan_mengubah_pixel() {
        let mut image = RasterImage::new(2, 2, Rgba8::TRANSPARENT).expect("gambar valid");
        let red = Rgba8::rgba(255, 0, 0, 255);
        image.set_pixel(1, 0, red).expect("koordinat valid");
        assert_eq!(image.pixel(1, 0), Ok(red));
    }

    #[test]
    fn menolak_dimensi_nol_dan_koordinat_di_luar_gambar() {
        assert_eq!(
            RasterImage::new(0, 2, Rgba8::TRANSPARENT),
            Err(RasterImageError::ZeroDimension)
        );
        let image = RasterImage::new(2, 2, Rgba8::TRANSPARENT).expect("gambar valid");
        assert_eq!(image.pixel(2, 0), Err(RasterImageError::PixelOutOfBounds));
    }

    #[test]
    fn menolak_buffer_rgba8_dengan_panjang_salah() {
        assert_eq!(
            RasterImage::from_rgba8(2, 2, vec![0; 15]),
            Err(RasterImageError::BufferLengthMismatch)
        );
    }

    #[test]
    fn layer_baru_transparan_dan_masuk_di_atas() {
        let mut stack = LayerStack::new(8, 8).expect("stack valid");
        let bottom = stack.add_layer("Background").expect("id tersedia");
        let top = stack.add_layer("Ink").expect("id tersedia");

        assert_eq!(stack.layers().len(), 2);
        assert_eq!(stack.layers()[0].id(), bottom);
        assert_eq!(stack.layers()[1].id(), top);
        assert_eq!(stack.layer(top).expect("layer ada").opacity(), 255);
        assert_eq!(
            stack.layer(top).expect("layer ada").image().pixel(0, 0),
            Ok(Rgba8::TRANSPARENT)
        );
    }

    #[test]
    fn properti_layer_dapat_diubah() {
        let mut stack = LayerStack::new(4, 4).expect("stack valid");
        let id = stack.add_layer("Layer 1").expect("id tersedia");
        let layer = stack.layer_mut(id).expect("layer ada");
        layer.set_name("Line Art");
        layer.set_visible(false);
        layer.set_opacity(128);

        let layer = stack.layer(id).expect("layer ada");
        assert_eq!(layer.name(), "Line Art");
        assert!(!layer.is_visible());
        assert_eq!(layer.opacity(), 128);
    }

    #[test]
    fn layer_dapat_dipindahkan_dan_dihapus() {
        let mut stack = LayerStack::new(4, 4).expect("stack valid");
        let first = stack.add_layer("First").expect("id tersedia");
        let second = stack.add_layer("Second").expect("id tersedia");
        stack.move_layer(second, 0).expect("indeks valid");
        assert_eq!(stack.layers()[0].id(), second);
        assert_eq!(stack.remove_layer(first).expect("layer ada").id(), first);
        assert!(stack.layer(first).is_none());
    }

    #[test]
    fn composite_menggabungkan_layer_dari_bawah_ke_atas() {
        let mut stack = LayerStack::new(1, 1).expect("stack valid");
        let background = stack.add_layer("Background").expect("id tersedia");
        let foreground = stack.add_layer("Foreground").expect("id tersedia");
        stack
            .layer_mut(background)
            .expect("background ada")
            .image_mut()
            .set_pixel(0, 0, Rgba8::rgba(0, 0, 255, 255))
            .expect("koordinat valid");
        stack
            .layer_mut(foreground)
            .expect("foreground ada")
            .image_mut()
            .set_pixel(0, 0, Rgba8::rgba(255, 0, 0, 255))
            .expect("koordinat valid");

        assert_eq!(
            stack.composite().pixel(0, 0),
            Ok(Rgba8::rgba(255, 0, 0, 255))
        );
    }

    #[test]
    fn composite_menghormati_visibility_dan_opacity() {
        let mut stack = LayerStack::new(1, 1).expect("stack valid");
        let base = stack.add_layer("Base").expect("id tersedia");
        let overlay = stack.add_layer("Overlay").expect("id tersedia");
        stack
            .layer_mut(base)
            .expect("base ada")
            .image_mut()
            .set_pixel(0, 0, Rgba8::rgba(0, 0, 255, 255))
            .expect("koordinat valid");
        let top = stack.layer_mut(overlay).expect("overlay ada");
        top.image_mut()
            .set_pixel(0, 0, Rgba8::rgba(255, 0, 0, 255))
            .expect("koordinat valid");
        top.set_opacity(0);

        assert_eq!(
            stack.composite().pixel(0, 0),
            Ok(Rgba8::rgba(0, 0, 255, 255))
        );
        stack
            .layer_mut(overlay)
            .expect("overlay ada")
            .set_opacity(128);
        let blended = stack.composite().pixel(0, 0).expect("piksel valid");
        assert!(blended.r >= 127 && blended.r <= 128);
        assert_eq!(blended.b, 127);

        stack
            .layer_mut(overlay)
            .expect("overlay ada")
            .set_visible(false);
        assert_eq!(
            stack.composite().pixel(0, 0),
            Ok(Rgba8::rgba(0, 0, 255, 255))
        );
    }

    #[test]
    fn try_composite_mengembalikan_gambar_rgba8_valid() {
        let mut stack = LayerStack::new(2, 1).expect("stack valid");
        let id = stack.add_layer("Ink").expect("id tersedia");
        stack
            .layer_mut(id)
            .expect("layer ada")
            .image_mut()
            .set_pixel(1, 0, Rgba8::rgba(12, 34, 56, 255))
            .expect("koordinat valid");

        let image = stack.try_composite().expect("composite berhasil");
        assert_eq!(image.width(), 2);
        assert_eq!(image.height(), 1);
        assert_eq!(image.pixels().len(), 8);
        assert_eq!(image.pixel(1, 0), Ok(Rgba8::rgba(12, 34, 56, 255)));
    }

    #[test]
    fn menolak_indeks_layer_yang_tidak_valid() {
        let mut stack = LayerStack::new(4, 4).expect("stack valid");
        let id = stack.add_layer("Layer").expect("id tersedia");
        assert_eq!(stack.move_layer(id, 1), Err(LayerStackError::InvalidIndex));
    }

    #[test]
    fn layer_history_undo_redo_add_remove_move_and_properties() {
        let mut stack = LayerStack::new(2, 2).expect("stack valid");
        let mut history = LayerHistory::new(16);

        let background = LayerCommand::add(&mut stack, "Background").expect("add valid");
        history.push(background);
        let ink = LayerCommand::add(&mut stack, "Ink").expect("add valid");
        history.push(ink);
        assert_eq!(stack.layers().len(), 2);

        history.undo(&mut stack).expect("undo add");
        assert_eq!(stack.layers().len(), 1);
        history.redo(&mut stack).expect("redo add");
        assert_eq!(stack.layers().len(), 2);

        let ink_id = stack.layers()[1].id();
        let rename = LayerCommand::rename(&mut stack, ink_id, "Line Art").expect("rename valid");
        history.push(rename);
        let visibility =
            LayerCommand::set_visibility(&mut stack, ink_id, false).expect("visibility valid");
        history.push(visibility);
        let opacity = LayerCommand::set_opacity(&mut stack, ink_id, 128).expect("opacity valid");
        history.push(opacity);

        history.undo(&mut stack).expect("undo opacity");
        assert_eq!(stack.layer(ink_id).expect("layer exists").opacity(), 255);
        history.undo(&mut stack).expect("undo visibility");
        assert!(stack.layer(ink_id).expect("layer exists").is_visible());
        history.undo(&mut stack).expect("undo rename");
        assert_eq!(stack.layer(ink_id).expect("layer exists").name(), "Ink");

        let move_command = LayerCommand::move_to(&mut stack, ink_id, 0).expect("move valid");
        history.push(move_command);
        assert_eq!(stack.layers()[0].id(), ink_id);
        history.undo(&mut stack).expect("undo move");
        assert_eq!(stack.layers()[1].id(), ink_id);

        let remove = LayerCommand::remove(&mut stack, ink_id).expect("remove valid");
        history.push(remove);
        assert!(stack.layer(ink_id).is_none());
        history.undo(&mut stack).expect("undo remove");
        assert!(stack.layer(ink_id).is_some());
        history.redo(&mut stack).expect("redo remove");
        assert!(stack.layer(ink_id).is_none());
    }
}
