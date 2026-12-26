//! A picture cut into the tiles a map numbers.

use rivet_assets::Picture;

/// The tiles of a picture, numbered row by row.
#[derive(Clone, Debug)]
pub struct TileSet {
    picture: Picture,
    side: u32,
}

impl TileSet {
    /// Cuts `picture` into squares of `side` pixels; `None` when it is smaller than one tile.
    /// Pixels beyond the last whole tile are ignored.
    pub fn new(picture: Picture, side: u16) -> Option<TileSet> {
        let side = u32::from(side.max(1));
        (picture.width >= side && picture.height >= side).then_some(TileSet { picture, side })
    }

    /// The side of a tile in pixels.
    pub fn side(&self) -> u32 {
        self.side
    }

    /// Tiles in a row.
    pub fn columns(&self) -> u32 {
        self.picture.width / self.side
    }

    /// Rows of tiles.
    pub fn rows(&self) -> u32 {
        self.picture.height / self.side
    }

    /// How many tiles there are; at least one.
    pub fn count(&self) -> u32 {
        self.columns() * self.rows()
    }

    /// The pixel at `x`, `y` of `tile`, or `None` if there is no such
    /// tile.
    pub fn pixel(&self, tile: u32, x: u32, y: u32) -> Option<[u8; 4]> {
        if tile >= self.count() || x >= self.side || y >= self.side {
            return None;
        }
        let left = (tile % self.columns()) * self.side;
        let top = (tile / self.columns()) * self.side;
        let index = (top + y) * self.picture.width + left + x;
        self.picture.pixels.get(index as usize).copied()
    }
}
