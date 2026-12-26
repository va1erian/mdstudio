//! Packs maps into two tables.
//!
//! Large maps repeat themselves: ground and buildings are put together from few pieces.
//! So a map is stored as blocks of 2 by 2 cells, and all maps of a program share one
//! table with the cells of each different block. `__map_at` in `prelude/screen.rv` reads
//! them.

use std::collections::HashMap;

use rivet_assets::Map;

/// The cells of a block, row by row.
type Block = [i32; 4];

/// How many cells a block has.
pub const BLOCK_CELLS: usize = 4;

/// Appends a map to the table `maps` as `[width, height, block...]`, where a block is the
/// position of its cells in the table `blocks`, and gives the place where it begins.
/// Blocks at the edge of an odd side are filled up with empty cells.
pub fn pack(map: &Map, maps: &mut Vec<i32>, blocks: &mut Vec<i32>) -> usize {
    let known = blocks.chunks_exact(BLOCK_CELLS).enumerate();
    let mut places: HashMap<Block, usize> = known
        .map(|(at, cells)| ([cells[0], cells[1], cells[2], cells[3]], at * BLOCK_CELLS))
        .collect();
    let start = maps.len();
    maps.extend([i32::from(map.width), i32::from(map.height)]);
    let cell = |x, y| i32::from(map.get(x, y).unwrap_or(Map::EMPTY));
    for y in (0..map.height).step_by(2) {
        for x in (0..map.width).step_by(2) {
            let block = [
                cell(x, y),
                cell(x + 1, y),
                cell(x, y + 1),
                cell(x + 1, y + 1),
            ];
            let place = *places.entry(block).or_insert_with(|| {
                blocks.extend(block);
                blocks.len() - BLOCK_CELLS
            });
            maps.push(place as i32);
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
        let (mut maps, mut blocks) = (vec![0, 0], vec![0xFFFF; 4]);
        assert_eq!(pack(&map, &mut maps, &mut blocks), 2);
        assert_eq!(maps[2..], [5, 3, 4, 4, 8, 12, 0, 0]);
        assert_eq!(blocks[4..8], [1, 2, 3, 4]);
        assert_eq!(blocks[8..12], [7, 0xFFFF, 8, 0xFFFF]);
        let size = blocks.len();
        assert_eq!(pack(&map, &mut maps, &mut blocks), 10);
        assert_eq!(maps[2..10], maps[10..18]);
        assert_eq!(blocks.len(), size);
    }
}
