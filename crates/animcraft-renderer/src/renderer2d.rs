//! Validated 2D primitives and conversion into a backend-neutral draw list.

/// RGBA color in 8-bit, non-premultiplied form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
    pub const BLACK: Self = Self::rgba(0, 0, 0, 255);
    pub const WHITE: Self = Self::rgba(255, 255, 255, 255);

    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

/// Rectangle in pixel coordinates, with origin at the top-left of the viewport.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A 2D vertex in normalized device coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vertex2D {
    pub position: [f32; 2],
    pub color: Color,
}

/// Backend-neutral indexed geometry for one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawFrame2D {
    pub viewport_width: u32,
    pub viewport_height: u32,
    pub vertices: Vec<Vertex2D>,
    pub indices: Vec<u32>,
}

impl DrawFrame2D {
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    /// Validates geometry before it crosses the GPU backend boundary.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.viewport_width == 0 || self.viewport_height == 0 {
            return Err("Ukuran viewport harus lebih besar dari nol");
        }
        if self.indices.len() % 3 != 0 {
            return Err("Jumlah indeks harus membentuk triangle");
        }
        if self
            .vertices
            .iter()
            .any(|vertex| !vertex.position[0].is_finite() || !vertex.position[1].is_finite())
        {
            return Err("Posisi vertex harus berupa angka finite");
        }
        if self
            .indices
            .iter()
            .any(|index| *index as usize >= self.vertices.len())
        {
            return Err("Indeks mengacu ke vertex yang tidak tersedia");
        }
        Ok(())
    }
}

/// Minimal 2D-first renderer that converts pixel-space rectangles to NDC quads.
#[derive(Debug, Clone)]
pub struct Renderer2D {
    viewport_width: u32,
    viewport_height: u32,
    vertices: Vec<Vertex2D>,
    indices: Vec<u32>,
}

impl Renderer2D {
    pub fn new(viewport_width: u32, viewport_height: u32) -> Result<Self, &'static str> {
        if viewport_width == 0 || viewport_height == 0 {
            return Err("Ukuran viewport harus lebih besar dari nol");
        }
        Ok(Self {
            viewport_width,
            viewport_height,
            vertices: Vec::new(),
            indices: Vec::new(),
        })
    }

    /// Adds a filled rectangle as two indexed triangles.
    pub fn fill_rect(&mut self, rect: Rect, color: Color) -> Result<(), &'static str> {
        if !rect.x.is_finite()
            || !rect.y.is_finite()
            || !rect.width.is_finite()
            || !rect.height.is_finite()
            || rect.width <= 0.0
            || rect.height <= 0.0
        {
            return Err("Geometri persegi panjang tidak valid");
        }

        let base =
            u32::try_from(self.vertices.len()).map_err(|_| "Jumlah vertex melebihi batas")?;
        let last_index = base
            .checked_add(3)
            .ok_or("Jumlah vertex melebihi batas indeks")?;
        let left = (2.0 * rect.x / self.viewport_width as f32) - 1.0;
        let right = (2.0 * (rect.x + rect.width) / self.viewport_width as f32) - 1.0;
        let top = 1.0 - (2.0 * rect.y / self.viewport_height as f32);
        let bottom = 1.0 - (2.0 * (rect.y + rect.height) / self.viewport_height as f32);

        let positions = [[left, top], [right, top], [right, bottom], [left, bottom]];
        if positions.iter().flatten().any(|value| !value.is_finite()) {
            return Err("Transformasi geometri menghasilkan posisi non-finite");
        }

        self.vertices
            .extend(positions.map(|position| Vertex2D { position, color }));
        self.indices
            .extend([base, base + 1, base + 2, base, base + 2, last_index]);
        Ok(())
    }

    pub fn finish(self) -> DrawFrame2D {
        DrawFrame2D {
            viewport_width: self.viewport_width,
            viewport_height: self.viewport_height,
            vertices: self.vertices,
            indices: self.indices,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_menghasilkan_quad_dan_dua_triangle() {
        let mut renderer = Renderer2D::new(100, 100).expect("viewport valid");
        renderer
            .fill_rect(
                Rect {
                    x: 25.0,
                    y: 25.0,
                    width: 50.0,
                    height: 50.0,
                },
                Color::WHITE,
            )
            .expect("rectangle valid");

        let frame = renderer.finish();
        assert_eq!(frame.vertices.len(), 4);
        assert_eq!(frame.indices, vec![0, 1, 2, 0, 2, 3]);
        assert_eq!(frame.vertices[0].position, [-0.5, 0.5]);
        assert_eq!(frame.vertices[2].position, [0.5, -0.5]);
        assert_eq!(frame.validate(), Ok(()));
    }

    #[test]
    fn menolak_rectangle_berukuran_nol() {
        let mut renderer = Renderer2D::new(100, 100).expect("viewport valid");
        assert_eq!(
            renderer.fill_rect(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 10.0
                },
                Color::BLACK,
            ),
            Err("Geometri persegi panjang tidak valid")
        );
    }

    #[test]
    fn menolak_viewport_berukuran_nol() {
        assert!(Renderer2D::new(0, 100).is_err());
    }

    #[test]
    fn validasi_menolak_indeks_di_luar_vertex() {
        let frame = DrawFrame2D {
            viewport_width: 10,
            viewport_height: 10,
            vertices: vec![Vertex2D {
                position: [0.0, 0.0],
                color: Color::WHITE,
            }],
            indices: vec![0, 1, 0],
        };
        assert_eq!(
            frame.validate(),
            Err("Indeks mengacu ke vertex yang tidak tersedia")
        );
    }

    #[test]
    fn validasi_menolak_triangle_tidak_lengkap() {
        let frame = DrawFrame2D {
            viewport_width: 10,
            viewport_height: 10,
            vertices: Vec::new(),
            indices: vec![0, 1],
        };
        assert_eq!(
            frame.validate(),
            Err("Jumlah indeks harus membentuk triangle")
        );
    }

    #[test]
    fn validasi_menolak_posisi_non_finite() {
        let frame = DrawFrame2D {
            viewport_width: 10,
            viewport_height: 10,
            vertices: vec![Vertex2D {
                position: [f32::NAN, 0.0],
                color: Color::WHITE,
            }],
            indices: Vec::new(),
        };
        assert_eq!(
            frame.validate(),
            Err("Posisi vertex harus berupa angka finite")
        );
    }
}
