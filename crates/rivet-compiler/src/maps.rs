//! Packs maps into three pools.
//!
//! Large maps repeat themselves: ground and buildings are put together from few pieces.
//! So a map is stored as blocks of 2 by 2 cells, and all maps of a program share one
//! pool with the cells of each different block. A map is a header `[width, height,
//! start]`; from `start` on the pool of places says where each of its blocks is in the
//! pool of blocks. `__map_at` in `prelude/screen.rv` reads them.

use std::collections::HashMap;

use rivet_assets::Map;

/// The cells of a block, row by row.
type Block = [i32; BLOCK_CELLS];

/// How many cells a block has.
pub const BLOCK_CELLS: usize = 4;

/// Appends the header of a map to `maps` and the places of its blocks in `blocks` to
/// `places`, and gives the position of the header. Blocks at the edge of an odd side
/// are filled up with empty cells.
pub fn pack(map: &Map, maps: &mut Vec<i32>, places: &mut Vec<i32>, blocks: &mut Vec<i32>) -> usize {
    let known = blocks.as_chunks::<BLOCK_CELLS>().0.iter().enumerate();
    let mut found: HashMap<Block, usize> = known
        .map(|(at, cells)| (*cells, at * BLOCK_CELLS))
        .collect();
    let start = maps.len();
    let first = places.len() as i32;
    maps.extend([i32::from(map.width), i32::from(map.height), first]);
    let cell = |x, y| i32::from(map.get(x, y).unwrap_or(Map::EMPTY));
    for y in (0..map.height).step_by(2) {
        for x in (0..map.width).step_by(2) {
            let block = [
                cell(x, y),
                cell(x + 1, y),
                cell(x, y + 1),
                cell(x + 1, y + 1),
            ];
            let place = *found.entry(block).or_insert_with(|| {
                blocks.extend(block);
                blocks.len() - BLOCK_CELLS
            });
            places.push(place as i32);
        }
    }
    start
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_blocks_are_stored_once_for_all_maps() {
        let map = Map::parse("map 5 3\n1 2 1 2 7\n3 4 3 4 8\n1 2 . . .\n").expect("a map");
        let (mut maps, mut places) = (vec![0; 3], Vec::new());
        let mut blocks = vec![0xFFFF; 4];
        assert_eq!(pack(&map, &mut maps, &mut places, &mut blocks), 3);
        assert_eq!(maps[3..], [5, 3, 0]);
        assert_eq!(places, [4, 4, 8, 12, 0, 0]);
        assert_eq!(blocks[4..8], [1, 2, 3, 4]);
        assert_eq!(blocks[8..12], [7, 0xFFFF, 8, 0xFFFF]);
        let size = blocks.len();
        assert_eq!(pack(&map, &mut maps, &mut places, &mut blocks), 6);
        assert_eq!(maps[6..], [5, 3, 6]);
        assert_eq!(places[..6], places[6..]);
        assert_eq!(blocks.len(), size);
    }
}
