//! Colours, the picture being drawn, the letters of the names, and the packing of a picture into a
//! GIF frame.

use std::borrow::Cow;
use std::collections::HashMap;

/// An opaque colour.
pub type Rgb = [u8; 3];

/// The most colours a GIF frame shows beside the transparent one.
const GIF_COLOURS: usize = 255;

/// Mixes two colours, `share` of the second.
pub fn mix(a: Rgb, b: Rgb, share: f64) -> Rgb {
    std::array::from_fn(|i| {
        let (a, b) = (f64::from(a[i]), f64::from(b[i]));
        (a + (b - a) * share + 0.5) as u8
    })
}

/// A `0xrrggbb` colour.
pub const fn rgb(hex: u32) -> Rgb {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

/// A number from 0 up to 1 that depends only on `a` and `b`.
pub fn noise(a: i64, b: u32) -> f64 {
    let a = (a as u32)
        .wrapping_add(374_761_393)
        .wrapping_mul(668_265_263);
    let b = b.wrapping_add(1_274_126_177).wrapping_mul(2_246_822_519);
    let h = a ^ b;
    let h = (h ^ h >> 13).wrapping_mul(1_274_126_177);
    f64::from(h ^ h >> 16) / 4_294_967_296.0
}

/// The nearest whole number, halves going up.
pub fn round(x: f64) -> i32 {
    (x + 0.5).floor() as i32
}

/// A picture being drawn; `None` is transparent.
pub struct Canvas {
    pub width: i32,
    pub height: i32,
    pub dots: Vec<Option<Rgb>>,
}

impl Canvas {
    pub fn new(width: i32, height: i32, colour: Rgb) -> Canvas {
        Canvas {
            width,
            height,
            dots: vec![Some(colour); (width * height) as usize],
        }
    }

    /// A picture with nothing on it.
    pub fn clear(width: i32, height: i32) -> Canvas {
        Canvas {
            width,
            height,
            dots: vec![None; (width * height) as usize],
        }
    }

    /// Lays a picture of the same size over this one, its outline darkened by `shade`, so that
    /// pale things show in daylight.
    pub fn lay(&mut self, over: &Canvas, shade: f64) {
        let covered = |x: i32, y: i32| {
            let inside = (0..over.width).contains(&x) && (0..over.height).contains(&y);
            inside && over.dots[(y * over.width + x) as usize].is_some()
        };
        for (i, dot) in (0..).zip(&over.dots) {
            let (x, y) = (i % self.width, i / self.width);
            if let Some(colour) = *dot {
                self.dot(x, y, colour);
            } else if shade > 0.0
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(a, b)| covered(x + a, y + b))
            {
                self.tint(x, y, [24, 18, 44], shade);
            }
        }
    }

    /// The pixel at (x, y), or `None` outside the picture.
    pub fn at(&mut self, x: i32, y: i32) -> Option<&mut Option<Rgb>> {
        let inside = (0..self.width).contains(&x) && (0..self.height).contains(&y);
        inside.then(|| &mut self.dots[(y * self.width + x) as usize])
    }

    pub fn dot(&mut self, x: i32, y: i32, colour: Rgb) {
        if let Some(dot) = self.at(x, y) {
            *dot = Some(colour);
        }
    }

    /// Tints a pixel, `share` of the way to `colour`.
    pub fn tint(&mut self, x: i32, y: i32, colour: Rgb, share: f64) {
        if let Some(Some(dot)) = self.at(x, y) {
            *dot = mix(*dot, colour, share);
        }
    }

    pub fn row(&mut self, y: i32, colour: Rgb) {
        for x in 0..self.width {
            self.dot(x, y, colour);
        }
    }

    /// Draws a one-colour picture given as rows of `#` and `.`.
    pub fn stamp(&mut self, rows: &[&str], x: i32, y: i32, colour: Rgb) {
        for (y, row) in (y..).zip(rows) {
            for (x, cell) in (x..).zip(row.bytes()) {
                if cell == b'#' {
                    self.dot(x, y, colour);
                }
            }
        }
    }

    /// The picture with every pixel `k` by `k`.
    pub fn scaled(&self, k: i32) -> Canvas {
        let (width, height) = (self.width * k, self.height * k);
        let source = |i: i32| (i / width / k * self.width + i % width / k) as usize;
        Canvas {
            width,
            height,
            dots: (0..width * height).map(|i| self.dots[source(i)]).collect(),
        }
    }
}

/// The width of a name in letter pixels.
pub fn letters_width(name: &str) -> i32 {
    name.chars().map(|letter| glyph(letter).0 + 1).sum::<i32>() - 1
}

/// A letter's width and its rows from the top, the widest bit leftmost. Only the letters of the
/// agents' names are here; any other is a blank.
pub fn glyph(letter: char) -> (i32, [u8; 8]) {
    match letter {
        'A' => (5, [0x0e, 0x11, 0x1f, 0x11, 0x11, 0x11, 0x11, 0x00]),
        'C' => (5, [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e, 0x00]),
        'D' => (5, [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e, 0x00]),
        'G' => (5, [0x0f, 0x10, 0x13, 0x11, 0x11, 0x11, 0x0e, 0x00]),
        'H' => (5, [0x11, 0x11, 0x1f, 0x11, 0x11, 0x11, 0x11, 0x00]),
        'J' => (5, [0x01, 0x01, 0x01, 0x01, 0x01, 0x11, 0x0e, 0x00]),
        'K' => (5, [0x11, 0x12, 0x1c, 0x12, 0x11, 0x11, 0x11, 0x00]),
        'M' => (5, [0x11, 0x1b, 0x15, 0x11, 0x11, 0x11, 0x11, 0x00]),
        'O' => (5, [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e, 0x00]),
        'P' => (5, [0x1e, 0x11, 0x1e, 0x10, 0x10, 0x10, 0x10, 0x00]),
        'Q' => (5, [0x0e, 0x11, 0x11, 0x11, 0x11, 0x12, 0x0d, 0x00]),
        'R' => (5, [0x1e, 0x11, 0x1e, 0x11, 0x11, 0x11, 0x11, 0x00]),
        'T' => (5, [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x00]),
        'W' => (5, [0x11, 0x11, 0x11, 0x11, 0x15, 0x1b, 0x11, 0x00]),
        'a' => (5, [0x00, 0x00, 0x0e, 0x01, 0x0f, 0x11, 0x0f, 0x00]),
        'b' => (5, [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1e, 0x00]),
        'c' => (5, [0x00, 0x00, 0x0e, 0x11, 0x10, 0x11, 0x0e, 0x00]),
        'd' => (5, [0x01, 0x01, 0x0d, 0x13, 0x11, 0x11, 0x0f, 0x00]),
        'e' => (5, [0x00, 0x00, 0x0e, 0x11, 0x1f, 0x10, 0x0f, 0x00]),
        'f' => (4, [0x03, 0x04, 0x0f, 0x04, 0x04, 0x04, 0x04, 0x00]),
        'g' => (5, [0x00, 0x00, 0x0f, 0x11, 0x11, 0x0f, 0x01, 0x1e]),
        'h' => (5, [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11, 0x00]),
        'i' => (1, [0x01, 0x00, 0x01, 0x01, 0x01, 0x01, 0x01, 0x00]),
        'k' => (4, [0x08, 0x08, 0x09, 0x0a, 0x0c, 0x0a, 0x09, 0x00]),
        'l' => (2, [0x02, 0x02, 0x02, 0x02, 0x02, 0x02, 0x01, 0x00]),
        'm' => (5, [0x00, 0x00, 0x1a, 0x15, 0x15, 0x11, 0x11, 0x00]),
        'n' => (5, [0x00, 0x00, 0x1e, 0x11, 0x11, 0x11, 0x11, 0x00]),
        'o' => (5, [0x00, 0x00, 0x0e, 0x11, 0x11, 0x11, 0x0e, 0x00]),
        'p' => (5, [0x00, 0x00, 0x16, 0x19, 0x11, 0x1e, 0x10, 0x10]),
        'r' => (5, [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10, 0x00]),
        's' => (5, [0x00, 0x00, 0x0f, 0x10, 0x0e, 0x01, 0x1e, 0x00]),
        't' => (3, [0x02, 0x07, 0x02, 0x02, 0x02, 0x02, 0x01, 0x00]),
        'u' => (5, [0x00, 0x00, 0x11, 0x11, 0x11, 0x11, 0x0f, 0x00]),
        'v' => (5, [0x00, 0x00, 0x11, 0x11, 0x11, 0x0a, 0x04, 0x00]),
        'w' => (5, [0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0f, 0x00]),
        'x' => (5, [0x00, 0x00, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x00]),
        'y' => (5, [0x00, 0x00, 0x11, 0x11, 0x11, 0x0f, 0x01, 0x1e]),
        _ => (3, [0; 8]),
    }
}

/// A GIF frame holding the box round the drawn pixels of a picture `side` pixels wide, with an
/// exact palette of their colours. Past the most a palette holds, a colour takes the nearest one.
pub fn index_box(px: &[Option<Rgb>], side: usize) -> gif::Frame<'static> {
    let [left, top, width, height] = drawn_box(px, side);
    let mut index = HashMap::<Rgb, u8>::new();
    // Index 0 is the transparent colour; its RGB is never shown.
    let mut palette = vec![0u8; 3];
    let mut buffer = Vec::with_capacity(width * height);
    for y in top..top + height {
        for &p in &px[y * side + left..y * side + left + width] {
            buffer.push(p.map_or(0, |c| {
                *index.entry(c).or_insert_with(|| {
                    let known = palette.len() / 3;
                    if known > GIF_COLOURS {
                        return nearest(&palette, c);
                    }
                    palette.extend_from_slice(&c);
                    known as u8
                })
            }));
        }
    }
    gif::Frame {
        transparent: Some(0),
        left: left as u16,
        top: top as u16,
        width: width as u16,
        height: height as u16,
        palette: Some(palette),
        buffer: Cow::Owned(buffer),
        ..gif::Frame::default()
    }
}

/// The index of the palette's colour closest to `c`, never the transparent one.
fn nearest(palette: &[u8], c: Rgb) -> u8 {
    let away = |entry: &Rgb| -> u32 {
        let squares = entry
            .iter()
            .zip(c)
            .map(|(&a, b)| u32::from(a.abs_diff(b)).pow(2));
        squares.sum()
    };
    let entries = palette.as_chunks::<3>().0.iter().enumerate().skip(1);
    entries
        .min_by_key(|(_, entry)| away(entry))
        .map_or(0, |(i, _)| i as u8)
}

/// The box [left, top, width, height] round the drawn pixels of a picture `side` pixels wide; one
/// pixel if there are none, since a GIF frame cannot be empty.
fn drawn_box(px: &[Option<Rgb>], side: usize) -> [usize; 4] {
    let (mut x0, mut y0, mut x1, mut y1) = (side, px.len() / side, 0, 0);
    for (o, _) in px.iter().enumerate().filter(|(_, p)| p.is_some()) {
        let (x, y) = (o % side, o / side);
        (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
    }
    if x0 > x1 {
        [0, 0, 1, 1]
    } else {
        [x0, y0, x1 + 1 - x0, y1 + 1 - y0]
    }
}
