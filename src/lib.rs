//! SigmaOS-draw — raster drawing canvas.
//!
//! RGB pixel buffer with set_pixel, Bresenham lines, filled
//! rectangles/circles/triangles, hex color parsing, and PPM
//! export. Inspired by software rasterizers and netpbm.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);

impl Color {
    /// Parse "#rrggbb" or "rrggbb".
    pub fn from_hex(s: &str) -> Option<Color> {
        let h = s.strip_prefix('#').unwrap_or(s);
        if h.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some(Color(r, g, b))
    }
    pub fn to_hex(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.0, self.1, self.2)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CanvasDimension {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug)]
pub struct DrawCanvas {
    pub dim: CanvasDimension,
    pub background_hex: String,
    pixels: Vec<Color>,
}

impl DrawCanvas {
    pub fn new(w: u32, h: u32) -> Self {
        let bg = Color::from_hex("#ffffff").unwrap();
        Self {
            dim: CanvasDimension {
                width: w,
                height: h,
            },
            background_hex: "#ffffff".into(),
            pixels: vec![bg; (w * h) as usize],
        }
    }

    pub fn with_bg(w: u32, h: u32, bg_hex: &str) -> Self {
        let mut c = Self::new(w, h);
        if let Some(col) = Color::from_hex(bg_hex) {
            c.pixels.fill(col);
            c.background_hex = col.to_hex();
        }
        c
    }

    #[inline]
    fn idx(&self, x: i64, y: i64) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.dim.width as i64 || y >= self.dim.height as i64 {
            None
        } else {
            Some((y as u32 * self.dim.width + x as u32) as usize)
        }
    }

    pub fn set_pixel(&mut self, x: i64, y: i64, c: Color) {
        if let Some(i) = self.idx(x, y) {
            self.pixels[i] = c;
        }
    }

    pub fn get_pixel(&self, x: i64, y: i64) -> Option<Color> {
        self.idx(x, y).map(|i| self.pixels[i])
    }

    /// Bresenham line.
    pub fn line(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, c: Color) {
        let (mut x, mut y) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.set_pixel(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    /// Filled rectangle (inclusive bounds).
    pub fn fill_rect(&mut self, x: i64, y: i64, w: i64, h: i64, c: Color) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.set_pixel(xx, yy, c);
            }
        }
    }

    /// Filled circle via midpoint scan.
    pub fn fill_circle(&mut self, cx: i64, cy: i64, r: i64, c: Color) {
        let mut x = r;
        let mut y = 0i64;
        let mut err = 1 - r;
        while x >= y {
            for (dx, dy) in [
                (x, y),
                (y, x),
                (-y, x),
                (-x, y),
                (-x, -y),
                (-y, -x),
                (y, -x),
                (x, -y),
            ] {
                self.set_pixel(cx + dx, cy + dy, c);
            }
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    /// Filled triangle (scanline) from three vertices.
    #[allow(clippy::too_many_arguments)]
    pub fn fill_triangle(
        &mut self,
        x1: i64,
        y1: i64,
        x2: i64,
        y2: i64,
        x3: i64,
        y3: i64,
        c: Color,
    ) {
        // bounding box then barycentric-ish edge test
        let minx = x1.min(x2).min(x3);
        let maxx = x1.max(x2).max(x3);
        let miny = y1.min(y2).min(y3);
        let maxy = y1.max(y2).max(y3);
        for y in miny..=maxy {
            for x in minx..=maxx {
                if point_in_tri(x, y, x1, y1, x2, y2, x3, y3) {
                    self.set_pixel(x, y, c);
                }
            }
        }
    }

    /// Export as binary PPM (P6).
    pub fn to_ppm(&self) -> Vec<u8> {
        let mut out = format!("P6\n{} {}\n255\n", self.dim.width, self.dim.height).into_bytes();
        for p in &self.pixels {
            out.extend_from_slice(&[p.0, p.1, p.2]);
        }
        out
    }
}

#[allow(clippy::too_many_arguments)]
fn point_in_tri(px: i64, py: i64, x1: i64, y1: i64, x2: i64, y2: i64, x3: i64, y3: i64) -> bool {
    let d1 = (px - x2) * (y1 - y2) - (x1 - x2) * (py - y2);
    let d2 = (px - x3) * (y2 - y3) - (x2 - x3) * (py - y3);
    let d3 = (px - x1) * (y3 - y1) - (x3 - x1) * (py - y1);
    let neg = (d1 < 0) || (d2 < 0) || (d3 < 0);
    let pos = (d1 > 0) || (d2 > 0) || (d3 > 0);
    !(neg && pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_color() {
        assert_eq!(Color::from_hex("#ff0080"), Some(Color(255, 0, 128)));
        assert_eq!(Color::from_hex("00ff00").unwrap().to_hex(), "#00ff00");
        assert!(Color::from_hex("#fff").is_none());
    }

    #[test]
    fn draws_line() {
        let mut c = DrawCanvas::new(10, 10);
        let red = Color(255, 0, 0);
        c.line(0, 0, 9, 9, red);
        assert_eq!(c.get_pixel(0, 0), Some(red));
        assert_eq!(c.get_pixel(5, 5), Some(red));
        assert_eq!(c.get_pixel(9, 0), Some(Color(255, 255, 255)));
    }

    #[test]
    fn fills_rect() {
        let mut c = DrawCanvas::new(5, 5);
        c.fill_rect(1, 1, 2, 2, Color(0, 0, 0));
        assert_eq!(c.get_pixel(1, 1), Some(Color(0, 0, 0)));
        assert_eq!(c.get_pixel(2, 2), Some(Color(0, 0, 0)));
        assert_eq!(c.get_pixel(3, 1), Some(Color(255, 255, 255)));
    }

    #[test]
    fn circle_center() {
        let mut c = DrawCanvas::new(21, 21);
        c.fill_circle(10, 10, 5, Color(1, 2, 3));
        assert_eq!(c.get_pixel(10, 10), Some(Color(1, 2, 3)));
        assert_eq!(c.get_pixel(10, 6), Some(Color(1, 2, 3)));
        assert_eq!(c.get_pixel(10, 0), Some(Color(255, 255, 255)));
    }

    #[test]
    fn ppm_header() {
        let c = DrawCanvas::new(2, 2);
        let p = c.to_ppm();
        assert!(p.starts_with(b"P6\n2 2\n255\n"));
        assert_eq!(p.len(), 11 + 12);
    }
}
