//! Where the band ends and the page begins. A GIF's pixel is either there or not, so an edge that
//! fades does it by dropping pixels.

use crate::canvas::{Canvas, noise, round};
use crate::scenes::{PIXEL, W};

/// How the scene ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edge {
    /// A straight cut with round corners.
    Clean,
    /// The scene's coarse pixels thin out.
    Pixels,
    /// The same with the GIF's finest pixels, which looks like a mist.
    Mist,
    /// An uneven outline, as of a brush stroke.
    Torn,
}

/// The edges by the name the command line knows them by, the default one first.
pub const EDGES: [(&str, Edge); 4] = [
    ("clean", Edge::Clean),
    ("pixels", Edge::Pixels),
    ("mist", Edge::Mist),
    ("torn", Edge::Torn),
];

/// How far a fading edge reaches in, in grid pixels, from the sides, the top and the bottom.
const FADE: [f64; 3] = [15.0, 5.0, 4.5];

impl Edge {
    /// The room that agents and names leave at the sides and at the top, in grid pixels, so that
    /// the edge does not eat into them.
    pub fn room(self) -> (i32, i32) {
        match self {
            Edge::Clean => (0, 1),
            _ => (12, 5),
        }
    }

    /// Whether each pixel of a GIF that many grid rows high stays, row by row.
    pub fn mask(self, rows: i32) -> Vec<bool> {
        let (width, height) = (W * PIXEL, rows * PIXEL);
        let pixels = (0..width * height).map(|i| (i % width, i / width));
        pixels.map(|(x, y)| self.keeps(x, y, rows)).collect()
    }

    fn keeps(self, x: i32, y: i32, rows: i32) -> bool {
        let (column, row) = (x / PIXEL, y / PIXEL);
        let side = column.min(W - 1 - column);
        match self {
            Edge::Clean => {
                const RADIUS: i32 = 5;
                let up = row.min(rows - 1 - row);
                let (across, down) = ((RADIUS - side).max(0), (RADIUS - up).max(0));
                across * across + down * down <= RADIUS * RADIUS + 2
            }
            Edge::Pixels => thinned(column, row, rows, 1),
            Edge::Mist => thinned(x, y, rows, PIXEL),
            Edge::Torn => {
                // Small bites within larger ones, `long` pixels each along the edge.
                let bite = |at: i32, long: i32, seed: u32, deep: f64| {
                    let small = noise(at.div_euclid(long).into(), seed);
                    let large = noise((at + 3).div_euclid(long * 3).into(), seed + 1);
                    round((small * 0.55 + large * 0.45) * deep)
                };
                let seed = if column < W / 2 { 201 } else { 211 };
                let bow = 9 * (row - rows / 2).pow(2) / (rows / 2).pow(2);
                side >= bite(row, 2, seed, 11.0) + bow
                    && row >= bite(column, 4, 221, 5.0)
                    && rows - 1 - row >= bite(column, 5, 231, 4.0)
            }
        }
    }
}

/// Whether a pixel of an edge that thins out stays, on a grid `fine` times finer than the scene's.
fn thinned(x: i32, y: i32, rows: i32, fine: i32) -> bool {
    // The order in which the pixels of each four by four square go.
    const ORDER: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    let near = |away: i32, reach: f64| {
        let t = ((f64::from(away) + 0.5) / (reach * f64::from(fine))).min(1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let share = near(x.min(W * fine - 1 - x), FADE[0])
        * near(y, FADE[1])
        * near(rows * fine - 1 - y, FADE[2]);
    share > (f64::from(ORDER[(y % 4 * 4 + x % 4) as usize]) + 0.5) / 16.0
}

/// Leaves out of a picture what the mask does not keep.
pub fn cut(picture: &mut Canvas, mask: &[bool]) {
    for (dot, stays) in picture.dots.iter_mut().zip(mask) {
        if !stays {
            *dot = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::{HEIGHTS, Height};

    /// Every edge at every height, with what to call the two when a test fails.
    fn all() -> impl Iterator<Item = (String, Edge, Height)> {
        let pairs = EDGES
            .into_iter()
            .flat_map(|edge| HEIGHTS.map(|height| (edge, height)));
        pairs.map(|((edge, e), (height, h))| (format!("{edge}, {height}"), e, h))
    }

    #[test]
    fn no_edge_eats_into_agents_or_names() {
        for (name, edge, height) in all() {
            let (side, top) = edge.room();
            // Names keep eight more pixels from the sides, and agents more than that.
            let left = side * PIXEL + 8;
            for y in top * PIXEL + 1..(height.ground() + 1) * PIXEL {
                for x in left..W * PIXEL - left {
                    assert!(edge.keeps(x, y, height.rows()), "{name}: ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn every_edge_leaves_the_corners_to_the_page() {
        for (name, edge, height) in all() {
            for (x, y) in [(0, 0), (W * PIXEL - 1, 0), (0, height.rows() * PIXEL - 1)] {
                assert!(!edge.keeps(x, y, height.rows()), "{name}: ({x}, {y})");
            }
        }
    }
}
