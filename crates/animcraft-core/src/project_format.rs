//! Serialisasi biner berversi untuk menyimpan dan memuat proyek Animcraft.
//!
//! Format `ACFTPROJ` v1 (little-endian, bebas ketergantungan crate eksternal):
//! - Header: magic (8 byte `"ACFTPROJ"`), `format_version` (`u32`), `payload_len` (`u64`),
//!   `payload_crc32` (`u32`).
//! - Payload: `ProjectInfo` (`name`, `frames_per_second`, `width`, `height`),
//!   `canvas_width` (`u32`), `canvas_height` (`u32`), `layer_count` (`u32`), lalu setiap layer
//!   berisi `name`, `visible` (`u8`), `opacity` (`u8`), `pixel_len` (`u64`), dan byte RGBA8.
//!
//! `ProjectHistory` belum disertakan pada v1; ID layer baru dibuat ulang sesuai urutan
//! stack dari bawah ke atas saat file dimuat.

use crate::raster::{LayerStack, RasterImage, RasterImageError, RasterLayer, Rgba8};
use crate::{ProjectInfo, PROJECT_FORMAT_VERSION};

/// Penanda awal file proyek biner Animcraft.
pub const PROJECT_FILE_MAGIC: [u8; 8] = *b"ACFTPROJ";

/// Batas aman dimensi kanvas saat membaca file proyek.
pub const MAX_PROJECT_DIMENSION: u32 = 16_384;

/// Batas aman jumlah layer saat membaca file proyek.
pub const MAX_PROJECT_LAYERS: usize = 512;

/// Batas aman panjang nama proyek atau layer dalam byte UTF-8.
pub const MAX_NAME_BYTES: usize = 1_024;

/// Batas aman total byte payload saat membaca file proyek (512 MiB).
pub const MAX_PAYLOAD_BYTES: u64 = 512 * 1024 * 1024;

const HEADER_LEN: usize = 8 + 4 + 8 + 4;

/// Kesalahan saat menyimpan atau memuat format proyek berversi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectFormatError {
    InvalidMagic,
    UnsupportedVersion(u32),
    TruncatedData,
    TrailingBytes,
    PayloadTooLarge(u64),
    ChecksumMismatch { expected: u32, actual: u32 },
    InvalidUtf8,
    InvalidNameLength(usize),
    InvalidMetadata(&'static str),
    InvalidBoolean(u8),
    InvalidDimensions { width: u32, height: u32 },
    DimensionMismatch,
    TooManyLayers(usize),
    PixelLengthMismatch { expected: u64, actual: u64 },
    SizeOverflow,
    AllocationFailed,
    Image(RasterImageError),
}

impl From<RasterImageError> for ProjectFormatError {
    fn from(error: RasterImageError) -> Self {
        Self::Image(error)
    }
}

/// Hasil pemuatan proyek tervalidasi yang siap menggantikan dokumen aktif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadedProject {
    pub info: ProjectInfo,
    pub layers: LayerStack,
}

/// Menyimpan metadata proyek dan seluruh layer ke byte biner `ACFTPROJ` v1.
pub fn encode_project(
    info: &ProjectInfo,
    layers: &LayerStack,
) -> Result<Vec<u8>, ProjectFormatError> {
    validate_project_pair(info, layers)?;

    let layer_count = layers.layers().len();
    if layer_count > MAX_PROJECT_LAYERS {
        return Err(ProjectFormatError::TooManyLayers(layer_count));
    }

    let mut payload = Vec::new();
    write_string(&mut payload, &info.name)?;
    payload.extend_from_slice(&info.frames_per_second.to_le_bytes());
    payload.extend_from_slice(&info.width.to_le_bytes());
    payload.extend_from_slice(&info.height.to_le_bytes());
    payload.extend_from_slice(&layers.width().to_le_bytes());
    payload.extend_from_slice(&layers.height().to_le_bytes());
    let layer_count_u32 = u32::try_from(layer_count).map_err(|_| ProjectFormatError::SizeOverflow)?;
    payload.extend_from_slice(&layer_count_u32.to_le_bytes());

    for layer in layers.layers() {
        write_layer(&mut payload, layer, layers.width(), layers.height())?;
    }

    let payload_len = u64::try_from(payload.len()).map_err(|_| ProjectFormatError::SizeOverflow)?;
    if payload_len > MAX_PAYLOAD_BYTES {
        return Err(ProjectFormatError::PayloadTooLarge(payload_len));
    }

    let checksum = crc32(&payload);
    let total_len = HEADER_LEN
        .checked_add(payload.len())
        .ok_or(ProjectFormatError::SizeOverflow)?;

    let mut output = Vec::new();
    output
        .try_reserve_exact(total_len)
        .map_err(|_| ProjectFormatError::AllocationFailed)?;
    output.extend_from_slice(&PROJECT_FILE_MAGIC);
    output.extend_from_slice(&PROJECT_FORMAT_VERSION.to_le_bytes());
    output.extend_from_slice(&payload_len.to_le_bytes());
    output.extend_from_slice(&checksum.to_le_bytes());
    output.extend_from_slice(&payload);
    Ok(output)
}

/// Memvalidasi dan memuat proyek dari byte biner `ACFTPROJ` v1.
pub fn decode_project(bytes: &[u8]) -> Result<LoadedProject, ProjectFormatError> {
    if bytes.len() < HEADER_LEN {
        return Err(ProjectFormatError::TruncatedData);
    }

    let mut header = Cursor::new(bytes);
    let magic = header.read_exact(8)?;
    if magic != PROJECT_FILE_MAGIC {
        return Err(ProjectFormatError::InvalidMagic);
    }

    let version = header.read_u32()?;
    if version != PROJECT_FORMAT_VERSION {
        return Err(ProjectFormatError::UnsupportedVersion(version));
    }

    let payload_len_u64 = header.read_u64()?;
    if payload_len_u64 > MAX_PAYLOAD_BYTES {
        return Err(ProjectFormatError::PayloadTooLarge(payload_len_u64));
    }

    let expected_checksum = header.read_u32()?;
    let payload_len =
        usize::try_from(payload_len_u64).map_err(|_| ProjectFormatError::SizeOverflow)?;
    let payload = header.read_exact(payload_len)?;
    if !header.is_empty() {
        return Err(ProjectFormatError::TrailingBytes);
    }

    let actual_checksum = crc32(payload);
    if actual_checksum != expected_checksum {
        return Err(ProjectFormatError::ChecksumMismatch {
            expected: expected_checksum,
            actual: actual_checksum,
        });
    }

    let mut reader = Cursor::new(payload);
    let name = reader.read_string()?;
    let fps = reader.read_u32()?;
    let info_width = reader.read_u32()?;
    let info_height = reader.read_u32()?;
    let info = ProjectInfo::new(name, fps, info_width, info_height)
        .map_err(ProjectFormatError::InvalidMetadata)?;

    let canvas_width = reader.read_u32()?;
    let canvas_height = reader.read_u32()?;
    validate_dimensions(canvas_width, canvas_height)?;
    if info.width != canvas_width || info.height != canvas_height {
        return Err(ProjectFormatError::DimensionMismatch);
    }

    let layer_count_u32 = reader.read_u32()?;
    let layer_count =
        usize::try_from(layer_count_u32).map_err(|_| ProjectFormatError::SizeOverflow)?;
    if layer_count > MAX_PROJECT_LAYERS {
        return Err(ProjectFormatError::TooManyLayers(layer_count));
    }

    let expected_pixel_bytes = expected_rgba8_bytes(canvas_width, canvas_height)?;
    let mut stack = LayerStack::new(canvas_width, canvas_height)?;

    for _ in 0..layer_count {
        let layer_name = reader.read_string()?;
        let visible_byte = reader.read_u8()?;
        let visible = match visible_byte {
            0 => false,
            1 => true,
            other => return Err(ProjectFormatError::InvalidBoolean(other)),
        };
        let opacity = reader.read_u8()?;
        let pixel_len_u64 = reader.read_u64()?;
        if pixel_len_u64 != expected_pixel_bytes {
            return Err(ProjectFormatError::PixelLengthMismatch {
                expected: expected_pixel_bytes,
                actual: pixel_len_u64,
            });
        }
        let pixel_len =
            usize::try_from(pixel_len_u64).map_err(|_| ProjectFormatError::SizeOverflow)?;
        let pixel_slice = reader.read_exact(pixel_len)?;

        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(pixel_len)
            .map_err(|_| ProjectFormatError::AllocationFailed)?;
        pixels.extend_from_slice(pixel_slice);
        let image = RasterImage::from_rgba8(canvas_width, canvas_height, pixels)?;

        let layer_id = stack
            .add_layer(layer_name)
            .map_err(|_| ProjectFormatError::AllocationFailed)?;
        if let Some(layer) = stack.layer_mut(layer_id) {
            layer.set_visible(visible);
            layer.set_opacity(opacity);
            copy_image_pixels(layer.image_mut(), &image);
        }
    }

    if !reader.is_empty() {
        return Err(ProjectFormatError::TrailingBytes);
    }

    Ok(LoadedProject {
        info,
        layers: stack,
    })
}

fn validate_project_pair(
    info: &ProjectInfo,
    layers: &LayerStack,
) -> Result<(), ProjectFormatError> {
    ProjectInfo::new(
        info.name.clone(),
        info.frames_per_second,
        info.width,
        info.height,
    )
    .map_err(ProjectFormatError::InvalidMetadata)?;
    validate_dimensions(layers.width(), layers.height())?;
    if info.width != layers.width() || info.height != layers.height() {
        return Err(ProjectFormatError::DimensionMismatch);
    }
    Ok(())
}

fn validate_dimensions(width: u32, height: u32) -> Result<(), ProjectFormatError> {
    if width == 0 || height == 0 || width > MAX_PROJECT_DIMENSION || height > MAX_PROJECT_DIMENSION
    {
        return Err(ProjectFormatError::InvalidDimensions { width, height });
    }
    Ok(())
}

fn expected_rgba8_bytes(width: u32, height: u32) -> Result<u64, ProjectFormatError> {
    u64::from(width)
        .checked_mul(u64::from(height))
        .and_then(|pixels| pixels.checked_mul(4))
        .ok_or(ProjectFormatError::SizeOverflow)
}

fn write_layer(
    output: &mut Vec<u8>,
    layer: &RasterLayer,
    width: u32,
    height: u32,
) -> Result<(), ProjectFormatError> {
    let expected = expected_rgba8_bytes(width, height)?;
    let pixels = layer.image().pixels();
    let actual = u64::try_from(pixels.len()).map_err(|_| ProjectFormatError::SizeOverflow)?;
    if actual != expected {
        return Err(ProjectFormatError::PixelLengthMismatch { expected, actual });
    }
    write_string(output, layer.name())?;
    output.push(u8::from(layer.is_visible()));
    output.push(layer.opacity());
    output.extend_from_slice(&actual.to_le_bytes());
    output.extend_from_slice(pixels);
    Ok(())
}

fn write_string(output: &mut Vec<u8>, value: &str) -> Result<(), ProjectFormatError> {
    let bytes = value.as_bytes();
    if bytes.len() > MAX_NAME_BYTES {
        return Err(ProjectFormatError::InvalidNameLength(bytes.len()));
    }
    let len = u32::try_from(bytes.len()).map_err(|_| ProjectFormatError::SizeOverflow)?;
    output.extend_from_slice(&len.to_le_bytes());
    output.extend_from_slice(bytes);
    Ok(())
}

fn copy_image_pixels(destination: &mut RasterImage, source: &RasterImage) {
    let width = source.width();
    let height = source.height();
    for y in 0..height {
        for x in 0..width {
            let color = source.pixel(x, y).unwrap_or(Rgba8::TRANSPARENT);
            let _ = destination.set_pixel(x, y, color);
        }
    }
}

struct Cursor<'a> {
    bytes: &'a [u8],
    offset: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, offset: 0 }
    }

    fn is_empty(&self) -> bool {
        self.offset >= self.bytes.len()
    }

    fn read_exact(&mut self, len: usize) -> Result<&'a [u8], ProjectFormatError> {
        let end = self
            .offset
            .checked_add(len)
            .ok_or(ProjectFormatError::SizeOverflow)?;
        if end > self.bytes.len() {
            return Err(ProjectFormatError::TruncatedData);
        }
        let slice = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8, ProjectFormatError> {
        Ok(self.read_exact(1)?[0])
    }

    fn read_u32(&mut self) -> Result<u32, ProjectFormatError> {
        let slice = self.read_exact(4)?;
        let array: [u8; 4] = slice
            .try_into()
            .map_err(|_| ProjectFormatError::TruncatedData)?;
        Ok(u32::from_le_bytes(array))
    }

    fn read_u64(&mut self) -> Result<u64, ProjectFormatError> {
        let slice = self.read_exact(8)?;
        let array: [u8; 8] = slice
            .try_into()
            .map_err(|_| ProjectFormatError::TruncatedData)?;
        Ok(u64::from_le_bytes(array))
    }

    fn read_string(&mut self) -> Result<String, ProjectFormatError> {
        let len_u32 = self.read_u32()?;
        let len = usize::try_from(len_u32).map_err(|_| ProjectFormatError::SizeOverflow)?;
        if len > MAX_NAME_BYTES {
            return Err(ProjectFormatError::InvalidNameLength(len));
        }
        let slice = self.read_exact(len)?;
        let text = std::str::from_utf8(slice).map_err(|_| ProjectFormatError::InvalidUtf8)?;
        Ok(text.to_owned())
    }
}

/// Menghitung CRC-32 (polinomial IEEE 802.3 reversed `0xEDB88320`).
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project() -> (ProjectInfo, LayerStack) {
        let info = ProjectInfo::new("Uji Simpan", 24, 4, 2).expect("metadata valid");
        let mut stack = LayerStack::new(4, 2).expect("stack valid");
        let base = stack.add_layer("Sketsa").expect("layer base");
        if let Some(layer) = stack.layer_mut(base) {
            layer
                .image_mut()
                .set_pixel(1, 0, Rgba8::rgba(220, 40, 60, 255))
                .expect("pixel valid");
        }
        let accent = stack.add_layer("Aksen ✨").expect("layer accent");
        if let Some(layer) = stack.layer_mut(accent) {
            layer.set_visible(false);
            layer.set_opacity(128);
            layer
                .image_mut()
                .set_pixel(3, 1, Rgba8::rgba(20, 140, 240, 200))
                .expect("pixel valid");
        }
        (info, stack)
    }

    #[test]
    fn round_trip_proyek_multi_layer_dan_unicode() {
        let (info, stack) = sample_project();
        let encoded = encode_project(&info, &stack).expect("encode valid");
        let loaded = decode_project(&encoded).expect("decode valid");

        assert_eq!(loaded.info, info);
        assert_eq!(loaded.layers.layers().len(), 2);

        let first = &loaded.layers.layers()[0];
        assert_eq!(first.name(), "Sketsa");
        assert!(first.is_visible());
        assert_eq!(first.opacity(), 255);
        assert_eq!(first.image().pixel(1, 0), Ok(Rgba8::rgba(220, 40, 60, 255)));

        let second = &loaded.layers.layers()[1];
        assert_eq!(second.name(), "Aksen ✨");
        assert!(!second.is_visible());
        assert_eq!(second.opacity(), 128);
        assert_eq!(
            second.image().pixel(3, 1),
            Ok(Rgba8::rgba(20, 140, 240, 200))
        );
    }

    #[test]
    fn menolak_magic_salah_dan_versi_tidak_didukung() {
        let (info, stack) = sample_project();
        let mut bad_magic = encode_project(&info, &stack).expect("encode valid");
        bad_magic[0] = b'X';
        assert_eq!(decode_project(&bad_magic), Err(ProjectFormatError::InvalidMagic));

        let mut bad_version = encode_project(&info, &stack).expect("encode valid");
        bad_version[8..12].copy_from_slice(&999u32.to_le_bytes());
        assert_eq!(
            decode_project(&bad_version),
            Err(ProjectFormatError::UnsupportedVersion(999))
        );
    }

    #[test]
    fn menolak_checksum_rusak_dan_byte_berlebih() {
        let (info, stack) = sample_project();
        let mut corrupted = encode_project(&info, &stack).expect("encode valid");
        let last = corrupted.len() - 1;
        corrupted[last] ^= 0xFF;
        assert!(matches!(
            decode_project(&corrupted),
            Err(ProjectFormatError::ChecksumMismatch { .. })
        ));

        let mut trailing = encode_project(&info, &stack).expect("encode valid");
        trailing.push(0);
        assert_eq!(decode_project(&trailing), Err(ProjectFormatError::TrailingBytes));
    }

    #[test]
    fn menolak_data_terpotong_dan_ketidakcocokan_dimensi() {
        assert_eq!(decode_project(&[0u8; 4]), Err(ProjectFormatError::TruncatedData));

        let info = ProjectInfo::new("Mismatch", 24, 8, 8).expect("metadata valid");
        let stack = LayerStack::new(4, 4).expect("stack valid");
        assert_eq!(
            encode_project(&info, &stack),
            Err(ProjectFormatError::DimensionMismatch)
        );
    }
}
