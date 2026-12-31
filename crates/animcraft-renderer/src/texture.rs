//! Backend-neutral, validated texture pixel data.

/// Pixel layout accepted by the initial texture upload pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    /// Four 8-bit channels in red, green, blue, alpha order.
    Rgba8Unorm,
}

impl TextureFormat {
    /// Number of bytes occupied by one pixel.
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgba8Unorm => 4,
        }
    }
}

/// Errors returned when constructing CPU-side texture data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureDataError {
    ZeroDimension,
    SizeOverflow,
    DataLengthMismatch,
    AllocationFailed,
}

/// Owned, tightly packed texture pixels.
///
/// Rows are stored top-to-bottom, with RGBA channels in that order. This type
/// validates CPU data only; it does not allocate a GPU texture or imply that a
/// platform backend supports texture upload yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureData {
    width: u32,
    height: u32,
    format: TextureFormat,
    pixels: Vec<u8>,
}

impl TextureData {
    /// Creates an RGBA8 texture after validating dimensions and byte length.
    pub fn new_rgba8(width: u32, height: u32, pixels: Vec<u8>) -> Result<Self, TextureDataError> {
        Self::new(width, height, TextureFormat::Rgba8Unorm, pixels)
    }

    /// Copies a borrowed RGBA8 pixel buffer using fallible allocation.
    ///
    /// This is intended for renderer boundaries that receive pixels from a
    /// composited document without first allocating an intermediate Vec.
    pub fn try_from_rgba8_slice(
        width: u32,
        height: u32,
        pixels: &[u8],
    ) -> Result<Self, TextureDataError> {
        if width == 0 || height == 0 {
            return Err(TextureDataError::ZeroDimension);
        }
        let expected_len = usize::try_from(width)
            .ok()
            .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
            .and_then(|pixel_count| {
                pixel_count.checked_mul(TextureFormat::Rgba8Unorm.bytes_per_pixel())
            })
            .ok_or(TextureDataError::SizeOverflow)?;
        if pixels.len() != expected_len {
            return Err(TextureDataError::DataLengthMismatch);
        }
        let mut owned = Vec::new();
        owned
            .try_reserve_exact(expected_len)
            .map_err(|_| TextureDataError::AllocationFailed)?;
        owned.extend_from_slice(pixels);
        Self::new_rgba8(width, height, owned)
    }

    /// Creates tightly packed texture data in the selected pixel format.
    pub fn new(
        width: u32,
        height: u32,
        format: TextureFormat,
        pixels: Vec<u8>,
    ) -> Result<Self, TextureDataError> {
        if width == 0 || height == 0 {
            return Err(TextureDataError::ZeroDimension);
        }

        let expected_len = usize::try_from(width)
            .ok()
            .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
            .and_then(|pixel_count| pixel_count.checked_mul(format.bytes_per_pixel()))
            .ok_or(TextureDataError::SizeOverflow)?;

        if pixels.len() != expected_len {
            return Err(TextureDataError::DataLengthMismatch);
        }

        Ok(Self {
            width,
            height,
            format,
            pixels,
        })
    }

    pub const fn width(&self) -> u32 {
        self.width
    }

    pub const fn height(&self) -> u32 {
        self.height
    }

    pub const fn format(&self) -> TextureFormat {
        self.format
    }

    /// Returns the tightly packed, top-to-bottom pixel bytes.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    pub fn into_pixels(self) -> Vec<u8> {
        self.pixels
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menerima_texture_rgba8_dengan_ukuran_dan_byte_tepat() {
        let pixels = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 128,
        ];
        let texture = TextureData::new_rgba8(2, 2, pixels.clone()).expect("texture valid");

        assert_eq!(texture.width(), 2);
        assert_eq!(texture.height(), 2);
        assert_eq!(texture.format(), TextureFormat::Rgba8Unorm);
        assert_eq!(texture.pixels(), pixels);
    }

    #[test]
    fn menyalin_slice_rgba8_ke_texture_data() {
        let pixels = [10, 20, 30, 40, 50, 60, 70, 80];
        let texture = TextureData::try_from_rgba8_slice(2, 1, &pixels).expect("texture valid");
        assert_eq!(texture.pixels(), pixels);
        assert_eq!(texture.width(), 2);
        assert_eq!(texture.height(), 1);
    }

    #[test]
    fn menolak_slice_rgba8_dengan_panjang_salah() {
        assert_eq!(
            TextureData::try_from_rgba8_slice(2, 1, &[0; 7]),
            Err(TextureDataError::DataLengthMismatch)
        );
    }

    #[test]
    fn menolak_dimensi_nol() {
        assert_eq!(
            TextureData::new_rgba8(0, 1, Vec::new()),
            Err(TextureDataError::ZeroDimension)
        );
    }

    #[test]
    fn menolak_jumlah_byte_yang_tidak_cocok() {
        assert_eq!(
            TextureData::new_rgba8(2, 2, vec![0; 15]),
            Err(TextureDataError::DataLengthMismatch)
        );
    }

    #[test]
    fn menolak_perhitungan_ukuran_yang_overflow() {
        assert_eq!(
            TextureData::new_rgba8(u32::MAX, u32::MAX, Vec::new()),
            Err(TextureDataError::SizeOverflow)
        );
    }

    #[test]
    fn mempertahankan_urutan_byte_rgba() {
        let pixels = vec![10, 20, 30, 40];
        let texture = TextureData::new_rgba8(1, 1, pixels.clone()).expect("texture valid");
        assert_eq!(texture.into_pixels(), pixels);
    }
}
