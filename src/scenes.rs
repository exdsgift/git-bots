//! Where the agents walk: three dark scenes that take turns, and the frame round the band.

use crate::canvas::{Canvas, Rgb, mix, noise, rgb, round};
use std::f64::consts::TAU;

/// The coarse grid the band is drawn on, and the row the agents stand on.
pub const W: i32 = 280;
pub const H: i32 = 36;
pub const GROUND: i32 = 31;
/// Side of a grid pixel in the GIF.
pub const PIXEL: i32 = 3;
/// Frames in the loop. Everything that moves by itself repeats a whole number of times in it.
pub const FRAMES: usize = 360;

pub const NIGHT: Rgb = rgb(0x08070c);
pub const CREAM: Rgb = rgb(0xf0d796);
pub const FRAME: Rgb = rgb(0xa08a5c);
pub const DIM: Rgb = rgb(0x5e5344);
pub const SLATE: Rgb = rgb(0x2b3247);
pub const TEAL: Rgb = rgb(0x245c54);
pub const OLIVE: Rgb = rgb(0x6a7420);
pub const PURPLE: Rgb = rgb(0x48376e);
pub const INDIGO: Rgb = rgb(0x2a2860);
pub const RED: Rgb = rgb(0xe0476a);
pub const AMBER: Rgb = rgb(0xf5b02a);
pub const BLUE: Rgb = rgb(0x6f92e8);
pub const PLUM: Rgb = rgb(0x7d5a86);
pub const WOOD: Rgb = rgb(0x7a4a2c);
pub const STONE: Rgb = rgb(0x4a4a5c);
pub const GREEN: Rgb = rgb(0x5fc27a);
pub const WHITE: Rgb = [255, 255, 255];

/// Where the agents walk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// A forest at night: trees, mushrooms, the moon and fireflies.
    Forest,
    /// A crypt: bricks, torches, old things and a bat.
    Crypt,
    /// Nothing but stars and the ground.
    Night,
}

/// The scenes in the order they take turns.
pub const SCENES: [Scene; 3] = [Scene::Forest, Scene::Crypt, Scene::Night];

impl Scene {
    /// The scene of the `turn`th drawing: each takes its turn, over and over.
    pub fn of_turn(turn: u64) -> Scene {
        SCENES[(turn % SCENES.len() as u64) as usize]
    }

    /// Draws the scene's `f`th frame.
    pub fn draw(self, canvas: &mut Canvas, f: i32) {
        match self {
            Scene::Forest => forest(canvas, f),
            Scene::Crypt => crypt(canvas, f),
            Scene::Night => night(canvas, f),
        }
    }
}

/// The frame round the band: rounded corners, brighter where the light catches them.
pub fn border(canvas: &mut Canvas) {
    for y in [0, H - 1] {
        canvas.row(y, FRAME);
    }
    for y in 0..H {
        canvas.dot(0, y, FRAME);
        canvas.dot(W - 1, y, FRAME);
    }
    for (x, a) in [(0, 1), (W - 1, -1)] {
        for (y, b) in [(0, 1), (H - 1, -1)] {
            for (x, y) in [(x, y), (x + a, y), (x, y + b)] {
                canvas.dots[(y * W + x) as usize] = None;
            }
            for (x, y) in [(x + a, y + b), (x + 2 * a, y), (x, y + 2 * b)] {
                canvas.dot(x, y, CREAM);
            }
            canvas.dot(x + a, y + 2 * b, NIGHT);
            canvas.dot(x + 2 * a, y + b, NIGHT);
        }
    }
}

const TREE: &[&str] = &[
    "...#....", "..###...", "..###...", ".#####..", "#######.", ".#####..", "...#....", "..###...",
];
const OAK: &[&str] = &[
    "..###...", ".#####..", "##.####.", "####.##.", ".#####..", "...#....", "...#....", "..###...",
];
const BUSH: &[&str] = &[
    "", "", "", "..##....", ".####.##", "########", "#.######", ".######.",
];
const TUFT: &[&str] = &["", "", "", "", "", ".#..#...", "..#.#.#.", "..###.#."];
const MUSHROOM: &[&str] = &[
    "", "", "", "..###...", ".##.##..", ".#####..", "...#....", "...#....",
];
const MOON: &[&str] = &[
    "..###...", ".###....", "###.....", "###.....", "###....#", ".######.", "..####..",
];
const SKULL: &[&str] = &[
    "", ".#####..", "#######.", "#..#..#.", "###.###.", ".#####..", ".#.#.#..",
];
const BONE: &[&str] = &["", "", "", "", ".#....#.", "##.##.##", ".#....#."];
const CHEST: &[&str] = &[
    "", "", ".######.", "########", "###..###", "########", "#......#", "########",
];
const KEY: &[&str] = &["", "", "", ".##.....", "#..#####", ".##..#.#"];
const GRAVE: &[&str] = &[
    "..###...", ".#####..", ".##.##..", ".#...#..", ".##.##..", ".##.##..", ".#####..", "#######.",
];
const PILLAR: &[&str] = &[
    "######..", ".####...", ".#.##...", ".#.##...", ".#.##...", ".#.##...", ".####...", "######..",
];
const POT: &[&str] = &[
    "", "", "..###...", "...#....", ".#####..", ".#.###..", ".#####..", "..###...",
];
const TORCH: &[&str] = &[
    "", "", "", "", ".###....", "..#.....", "..#.....", "..#.....",
];
const FLAMES: [&[&str]; 2] = [
    &["...#....", ".##.....", ".###....", ".###...."],
    &["..#.....", "..##....", ".###....", ".###...."],
];
const BATS: [&[&str]; 2] = [
    &["", "", "...#....", ".#####..", "##.#.##.", "#.....#."],
    &["", "#.....#.", "##.#.##.", ".#####..", "...#...."],
];

/// Trees in two rows, the far one dimmer, with stars, fireflies, mushrooms and the moon.
fn forest(canvas: &mut Canvas, f: i32) {
    // Whole steps of `step` pixels it takes to cross the band.
    let across = |step: i32| 0..(W + step - 1) / step;
    for i in across(9) {
        let (there, kind) = (noise(i.into(), 1), noise(i.into(), 2));
        if there < 0.72 {
            let colour = if kind < 0.3 {
                INDIGO
            } else if kind < 0.6 {
                PURPLE
            } else {
                TEAL
            };
            let x = i * 9 + 1 + (noise(i.into(), 3) * 3.0) as i32;
            let y = GROUND - 13 - (noise(i.into(), 4) * 4.0) as i32;
            canvas.stamp(
                if kind < 0.5 { TREE } else { OAK },
                x,
                y,
                mix(colour, NIGHT, 0.52),
            );
        }
    }
    for i in across(11) {
        let (there, kind) = (noise(i.into(), 11), noise(i.into(), 12));
        let colour = match kind {
            k if k < 0.3 => TEAL,
            k if k < 0.5 => OLIVE,
            k if k < 0.75 => PURPLE,
            _ => INDIGO,
        };
        let plant = match there {
            t if t < 0.26 => TREE,
            t if t < 0.46 => OAK,
            t if t < 0.62 => BUSH,
            _ => continue,
        };
        canvas.stamp(
            plant,
            i * 11 + (noise(i.into(), 13) * 4.0) as i32,
            GROUND - 7,
            colour,
        );
    }
    canvas.stamp(MOON, W - 22, 4, CREAM);
    for i in across(14) {
        let x = (noise(i.into(), 21) * f64::from(W)) as i32;
        let y = 3 + (noise(i.into(), 22) * 14.0) as i32;
        if (f64::from(f) / 45.0 + noise(i.into(), 23)) % 1.0 < 0.8 {
            canvas.dot(
                x,
                y,
                if noise(i.into(), 24) < 0.3 {
                    DIM
                } else {
                    SLATE
                },
            );
        }
    }
    for i in across(35) {
        let turn = f64::from(f) / FRAMES as f64 * TAU * f64::from(1 + i % 3);
        let x = noise(i.into(), 31) * f64::from(W) + 9.0 * (turn + f64::from(i)).sin();
        let y = 20.0 + 5.0 * (turn * 2.0 + f64::from(i)).cos();
        if (f + i * 9) % 24 < 15 {
            canvas.dot(round(x), round(y), AMBER);
        }
    }
    for x in 0..W {
        let speck = noise(x.into(), 41);
        if speck < 0.30 {
            let y = GROUND
                + if speck < 0.1 {
                    1
                } else if speck < 0.2 {
                    2
                } else {
                    3
                };
            canvas.dot(
                x,
                y,
                if speck < 0.06 {
                    OLIVE
                } else if speck < 0.15 {
                    TEAL
                } else {
                    SLATE
                },
            );
        }
        if noise(x.into(), 42) < 0.75 {
            canvas.dot(x, GROUND, TEAL);
        }
    }
    for i in across(40) {
        let (plant, colour) = if noise(i.into(), 51) < 0.5 {
            (MUSHROOM, RED)
        } else {
            (TUFT, OLIVE)
        };
        canvas.stamp(
            plant,
            i * 40 + (noise(i.into(), 52) * 30.0) as i32,
            GROUND - 7,
            colour,
        );
    }
}

/// Bricks and flickering torches on the wall, old things on the floor, and a bat passing twice.
fn crypt(canvas: &mut Canvas, f: i32) {
    for y in (2..GROUND).step_by(5) {
        for x in (y / 5 % 2 * 6..W).step_by(12) {
            if noise(x.into(), y as u32) < 0.34 {
                canvas.stamp(&["#########.", ".........#", ".........#"], x, y, SLATE);
            }
        }
    }
    for (i, x) in (26..W).step_by(62).enumerate() {
        let tall = noise((f >> 1).into(), i as u32) < 0.5;
        for dy in -9..=9_i32 {
            for dx in -9..=9_i32 {
                let distance = f64::from(dx * dx + dy * dy).sqrt();
                if distance < if tall { 6.0 } else { 5.0 } {
                    canvas.tint(x + 2 + dx, 12 + dy, AMBER, 0.16);
                } else if distance < 9.0 && (dx + dy) & 1 != 0 {
                    canvas.tint(x + 2 + dx, 12 + dy, AMBER, 0.10);
                }
            }
        }
        canvas.stamp(TORCH, x, 10, WOOD);
        canvas.stamp(FLAMES[usize::from(tall)], x, 10, AMBER);
        canvas.dot(x + 2, 13, CREAM);
    }
    for (thing, x, up, colour) in [
        (SKULL, 8, 7, STONE),
        (PILLAR, 58, 8, STONE),
        (BONE, 75, 6, DIM),
        (GRAVE, 103, 7, SLATE),
        (POT, 128, 7, WOOD),
        (CHEST, 172, 7, WOOD),
        (PILLAR, 183, 8, STONE),
        (SKULL, 214, 7, PLUM),
        (KEY, 236, 6, AMBER),
        (GRAVE, 262, 7, SLATE),
    ] {
        canvas.stamp(thing, x, GROUND - up, colour);
    }
    let flown = f64::from(f) / FRAMES as f64 * 2.0 % 1.0;
    let (x, y) = (
        -10.0 + flown * f64::from(W + 20),
        6.0 + 3.0 * (flown * 25.0).sin(),
    );
    canvas.stamp(BATS[(f >> 1 & 1) as usize], round(x), round(y), PLUM);
    for x in 0..W {
        canvas.dot(x, GROUND, if x % 9 == 8 { NIGHT } else { STONE });
        for y in GROUND + 2..H {
            if (x + y) % 4 == 0 {
                canvas.dot(x, y, SLATE);
            }
        }
    }
}

/// A few twinkling stars over a bare line.
fn night(canvas: &mut Canvas, f: i32) {
    for i in 0..W / 10 {
        let x = (noise(i.into(), 61) * f64::from(W)) as i32;
        let y = 3 + (noise(i.into(), 62) * 24.0) as i32;
        let kind = noise(i.into(), 63);
        if (f64::from(f) / 60.0 + kind) % 1.0 < 0.82 {
            canvas.dot(
                x,
                y,
                match kind {
                    k if k < 0.12 => BLUE,
                    k if k < 0.2 => RED,
                    k if k < 0.3 => CREAM,
                    _ => SLATE,
                },
            );
        }
    }
    for x in (3..W).step_by(6) {
        canvas.dot(x, GROUND + 3, SLATE);
    }
    canvas.row(GROUND, DIM);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scenes_take_turns() {
        let turns: Vec<Scene> = (0..4).map(Scene::of_turn).collect();
        assert_eq!(
            turns,
            [Scene::Forest, Scene::Crypt, Scene::Night, Scene::Forest]
        );
    }
}
