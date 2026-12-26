//! Rasterizes tiles into RGBA images at an integer zoom: nearest neighbour,
//! whatever filtering the backend applies to scaled images.

use rivet_assets::Picture;
use xui_core::image::Image;
use xui_core::{Color, Theme};

use crate::map::{Camera, TileSet};

/// An RGBA buffer being drawn.
pub(super) struct Buffer {
    width: i32,
    height: i32,
    pixels: Vec<u8>,
}

impl Buffer {
    pub(super) fn new(width: i32, height: i32) -> Buffer {
        let (width, height) = (width.max(1), height.max(1));
        let len = width as usize * height as usize * 4;
        Buffer {
            width,
            height,
            pixels: vec![0; len],
        }
    }

    pub(super) fn into_image(self) -> Option<Image> {
        Image::from_rgba(self.width as u32, self.height as u32, self.pixels).ok()
    }

    /// Fills the part of the rectangle inside the buffer, blending by `alpha`
    /// over what is there (and leaving it opaque).
    pub(super) fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 3], alpha: u8) {
        let (left, right) = (x.max(0), x.saturating_add(w).min(self.width));
        let (top, bottom) = (y.max(0), y.saturating_add(h).min(self.height));
        if left >= right || alpha == 0 {
            return;
        }
        for row in top..bottom {
            let start = (row * self.width + left) as usize * 4;
            let end = (row * self.width + right) as usize * 4;
            let Some(span) = self.pixels.get_mut(start..end) else {
                continue;
            };
            for pixel in span.as_chunks_mut::<4>().0 {
                for (channel, &new) in pixel.iter_mut().zip(&color) {
                    *channel = blend(*channel, new, alpha);
                }
                pixel[3] = 255;
            }
        }
    }

    /// Writes this buffer into `target`, a transparent RGBA picture `width`
    /// pixels wide, at `at`, keeping its colours at `alpha` opacity.
    pub(super) fn copy_translucent(
        &self,
        target: &mut [u8],
        width: i32,
        (x, y): (i32, i32),
        alpha: u8,
    ) {
        for (row, line) in self
            .pixels
            .chunks_exact(self.width as usize * 4)
            .enumerate()
        {
            let start = ((y + row as i32) * width + x) as usize * 4;
            let Some(span) = target.get_mut(start..start + line.len()) else {
                continue;
            };
            let pixels = line.as_chunks::<4>().0;
            for (out, pixel) in span.as_chunks_mut::<4>().0.iter_mut().zip(pixels) {
                out[..3].copy_from_slice(&pixel[..3]);
                out[3] = if pixel[3] == 0 { 0 } else { alpha };
            }
        }
    }

    /// Draws tile `tile` with its top left at `x`, `y`, `zoom` pixels per tile
    /// pixel. A number outside the set is drawn
    /// as a crossed marker.
    pub(super) fn tile(
        &mut self,
        tiles: Option<&TileSet>,
        tile: u32,
        (x, y): (i32, i32),
        camera: &Camera,
        marker: [u8; 3],
    ) {
        let (zoom, side) = (camera.zoom(), camera.side());
        let known = tiles.filter(|set| tile < set.count());
        for ty in 0..side {
            for tx in 0..side {
                let color = match known {
                    Some(set) => set.pixel(tile, tx, ty).unwrap_or_default(),
                    None if tx == ty || tx + ty == side - 1 => {
                        [marker[0], marker[1], marker[2], 255]
                    }
                    None => [marker[0], marker[1], marker[2], 56],
                };
                let (px, py) = (x + tx as i32 * zoom, y + ty as i32 * zoom);
                self.fill(px, py, zoom, zoom, [color[0], color[1], color[2]], color[3]);
            }
        }
    }

    /// Draws the part of `picture` from `from` with this `size` at `x`, `y`.
    pub(super) fn picture(
        &mut self,
        picture: &Picture,
        from: (u32, u32),
        size: (u32, u32),
        (x, y): (i32, i32),
        zoom: i32,
        opacity: u8,
    ) {
        for (tx, ty, color) in part(picture, from, size) {
            let alpha = (u32::from(color[3]) * u32::from(opacity) / 255) as u8;
            let (px, py) = (x + tx as i32 * zoom, y + ty as i32 * zoom);
            self.fill(px, py, zoom, zoom, [color[0], color[1], color[2]], alpha);
        }
    }

    /// Makes this buffer, as large as the part, a part of `picture` that can be
    /// seen through.
    pub(super) fn stamp(
        &mut self,
        picture: &Picture,
        from: (u32, u32),
        size: (u32, u32),
        zoom: i32,
        opacity: u8,
    ) {
        for (tx, ty, color) in part(picture, from, size) {
            let (px, py) = (tx as i32 * zoom, ty as i32 * zoom);
            let solid = [color[0], color[1], color[2]];
            self.fill(px, py, zoom, zoom, solid, color[3]);
        }
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            pixel[3] = pixel[3].min(opacity);
        }
    }

    /// Fills the whole buffer with a colour that can be seen through.
    pub(super) fn wash(&mut self, [r, g, b]: [u8; 3], alpha: u8) {
        self.pixels.as_chunks_mut::<4>().0.fill([r, g, b, alpha]);
    }

    /// The checkerboard that shows through transparent tile pixels, anchored at
    /// the content origin.
    pub(super) fn checker(&mut self, camera: &Camera, cells: (u32, u32), look: &Look) {
        let content = camera.content(cells);
        let origin = camera.origin();
        let square = (camera.cell_size() / 2).max(4);
        let (left, top) = (-origin.0, -origin.1);
        let (right, bottom) = (left + content.0, top + content.1);
        self.fill(left, top, content.0, content.1, look.paper, 255);
        let mut row = top.max(0) - (top.max(0) - top) % square;
        while row < bottom.min(self.height) {
            let mut column = left.max(0) - (left.max(0) - left) % square;
            while column < right.min(self.width) {
                if ((column - left) / square + (row - top) / square) % 2 == 1 {
                    let w = square.min(right - column);
                    let h = square.min(bottom - row);
                    self.fill(column, row, w, h, look.check, 255);
                }
                column += square;
            }
            row += square;
        }
    }

    /// Lines every `every` pixels of the level across the content.
    pub(super) fn lines(
        &mut self,
        camera: &Camera,
        cells: (u32, u32),
        every: (i32, i32),
        (color, alpha): ([u8; 3], u8),
    ) {
        let content = camera.content(cells);
        let origin = camera.origin();
        let (left, top) = (-origin.0, -origin.1);
        let step = |every: i32| (every.max(1) * camera.zoom()) as usize;
        // The last line sits inside the content rather than beside it.
        for x in (0..=content.0).step_by(step(every.0)) {
            let x = left + x.min(content.0 - 1);
            self.fill(x, top, 1, content.1, color, alpha);
        }
        for y in (0..=content.1).step_by(step(every.1)) {
            let y = top + y.min(content.1 - 1);
            self.fill(left, y, content.0, 1, color, alpha);
        }
    }
}

/// The pixels of a part of `picture`, with their places in the part.
fn part(
    picture: &Picture,
    from: (u32, u32),
    size: (u32, u32),
) -> impl Iterator<Item = (u32, u32, [u8; 4])> {
    let places = (0..size.1).flat_map(move |y| (0..size.0).map(move |x| (x, y)));
    places.filter_map(move |(x, y)| {
        let (px, py) = (from.0 + x, from.1 + y);
        let index = py as usize * picture.width as usize + px as usize;
        let color = picture.pixels.get(index).filter(|_| px < picture.width)?;
        Some((x, y, *color))
    })
}

fn blend(under: u8, over: u8, alpha: u8) -> u8 {
    let a = u32::from(alpha);
    ((u32::from(over) * a + u32::from(under) * (255 - a) + 127) / 255) as u8
}

/// The colours of a grid, all taken from the theme's semantic tokens.
pub(super) struct Look {
    /// Around the content.
    pub desk: [u8; 3],
    /// The two squares of the transparency checkerboard.
    pub paper: [u8; 3],
    pub check: [u8; 3],
    pub grid: [u8; 3],
    pub accent: [u8; 3],
    pub missing: [u8; 3],
}

impl Look {
    pub(super) fn new(theme: &Theme) -> Look {
        let input = rgb(theme.input_background);
        let text = rgb(theme.text);
        // Off the input colour, so that white tiles still show on a light theme.
        let shade = |alpha| [0, 1, 2].map(|i| blend(input[i], text[i], alpha));
        let (paper, check) = if theme.is_dark {
            (shade(10), shade(20))
        } else {
            (shade(24), shade(42))
        };
        Look {
            desk: rgb(theme.background),
            paper,
            check,
            grid: rgb(theme.text_secondary),
            accent: rgb(theme.accent),
            missing: rgb(theme.danger),
        }
    }
}

fn rgb(color: Color) -> [u8; 3] {
    [color.r, color.g, color.b]
}

#[cfg(test)]
mod tests {
    use rivet_assets::Picture;

    use super::*;

    #[test]
    fn tiles_are_scaled_without_filtering_and_clipped() {
        let mut pixels = vec![[0, 0, 0, 255]; 64];
        pixels[1] = [255, 0, 0, 255];
        let set = TileSet::new(
            Picture {
                width: 8,
                height: 8,
                pixels,
            },
            8,
        )
        .unwrap();
        let camera = Camera::new(3, 8, false);
        let mut buffer = Buffer::new(5, 3);
        // Partly off both edges: nothing panics, and each pixel is a block.
        buffer.tile(Some(&set), 0, (-1, -1), &camera, [9, 9, 9]);
        let image = buffer.into_image().unwrap();
        assert_eq!(image.pixel(1, 1), Some([0, 0, 0, 255]));
        assert_eq!(image.pixel(2, 1), Some([255, 0, 0, 255]));
        assert_eq!(image.pixel(4, 1), Some([255, 0, 0, 255]));
    }
}
