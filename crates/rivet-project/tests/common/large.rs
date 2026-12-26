//! Large maps and paintings whose contents follow from their numbers, so that a test
//! knows what every cell of them is.

use std::fmt::Write as _;

use rivet_machine::encode_png;
use rivet_project::Unsaved;

/// The most a map may be wide or high.
pub const SIDE: usize = 256;
/// Blocks of 2 by 2 cells in a map of that size.
pub const FULL: usize = (SIDE / 2) * (SIDE / 2);
/// The cells of a painting of 320 by 224 pixels.
pub const PAINTED: usize = 40 * 28;

/// The colours of the paintings, one for each solid tile.
pub const COLOURS: [[u8; 4]; 4] = [
    [255, 0, 0, 255],
    [0, 255, 0, 255],
    [0, 0, 255, 255],
    [255, 255, 255, 255],
];

/// The cells of the `n`th different block: its number in base 16.
pub fn block(n: usize) -> [usize; 4] {
    [n >> 12 & 15, n >> 8 & 15, n >> 4 & 15, n & 15]
}

/// A map of `width` by `height` blocks, of which the first is the `first`th block of
/// all maps; block `n` of all of them is the `kind(n)`th different one.
pub fn map(width: usize, height: usize, first: usize, kind: impl Fn(usize) -> usize) -> Vec<u8> {
    let mut text = format!("map {} {}\n", width * 2, height * 2);
    for y in 0..height * 2 {
        for x in 0..width * 2 {
            let cells = block(kind(first + y / 2 * width + x / 2));
            let _ = write!(text, "{} ", cells[y % 2 * 2 + x % 2]);
        }
        text.push('\n');
    }
    text.into_bytes()
}

/// The colour of tile `at` of painting `number`. Paintings that are 32 or 64 apart
/// differ too, as those are what a number with a bit too few would mix up.
pub fn colour(number: usize, at: usize) -> usize {
    (at + at / 40 + number + number / 32) % COLOURS.len()
}

/// Painting `number`, whose 1120 tiles are of four colours.
pub fn painting(number: usize) -> Vec<u8> {
    let pixels = (0..320 * 224).flat_map(|pixel| {
        let tile = pixel / 320 / 8 * 40 + pixel % 320 / 8;
        COLOURS[colour(number, tile)]
    });
    encode_png(320, 224, &pixels.collect::<Vec<u8>>()).expect("a picture")
}

/// The declarations of `count` paintings, and their files.
pub fn paintings(count: usize, files: &mut Unsaved) -> String {
    let mut declarations = String::new();
    for number in 0..count {
        let _ = writeln!(declarations, "let P{number} = tiles(\"p{number}.png\");");
        files.insert(format!("p{number}.png"), painting(number));
    }
    declarations
}

/// Which of red, green and blue are bright at a pixel.
pub fn bright(picture: &[u8], width: u32, (x, y): (usize, usize)) -> [bool; 3] {
    let at = (y * width as usize + x) * 4;
    [0, 1, 2].map(|part| picture[at + part] > 128)
}

pub fn parts(colour: [u8; 4]) -> [bool; 3] {
    [0, 1, 2].map(|part| colour[part] > 128)
}
