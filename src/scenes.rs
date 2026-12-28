//! Where the agents walk: five scenes that take turns, four by day and a crypt.

use crate::canvas::{Canvas, Rgb, mix, noise, rgb, round};
use std::f64::consts::TAU;

/// The width of the coarse grid the band is drawn on.
pub const W: i32 = 280;
/// Side of a grid pixel in the GIF.
pub const PIXEL: i32 = 3;
/// Frames in the loop. Everything that moves by itself repeats a whole number of times in it.
pub const FRAMES: usize = 360;

pub const NIGHT: Rgb = rgb(0x08070c);
pub const CREAM: Rgb = rgb(0xf0d796);
pub const DIM: Rgb = rgb(0x5e5344);
pub const SLATE: Rgb = rgb(0x2b3247);
pub const RED: Rgb = rgb(0xe0476a);
pub const AMBER: Rgb = rgb(0xf5b02a);
pub const BLUE: Rgb = rgb(0x6f92e8);
pub const PLUM: Rgb = rgb(0x7d5a86);
pub const WOOD: Rgb = rgb(0x7a4a2c);
pub const STONE: Rgb = rgb(0x4a4a5c);
pub const GREEN: Rgb = rgb(0x5fc27a);
pub const WHITE: Rgb = [255, 255, 255];

/// How much of the scene shows above and below the agents, who are as big in each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Height {
    Low,
    Medium,
    Tall,
}

/// The heights by the name the command line knows them by, the default one first.
pub const HEIGHTS: [(&str, Height); 3] = [
    ("medium", Height::Medium),
    ("low", Height::Low),
    ("tall", Height::Tall),
];

impl Height {
    /// The rows of the grid.
    pub fn rows(self) -> i32 {
        match self {
            Height::Low => 36,
            Height::Medium => 48,
            Height::Tall => 60,
        }
    }

    /// The row the agents stand on.
    pub fn ground(self) -> i32 {
        match self {
            Height::Low => 31,
            Height::Medium => 41,
            Height::Tall => 51,
        }
    }

    /// A length as it is at medium height, stretched or shrunk to this one.
    fn fit(self, length: f64) -> i32 {
        round(length * f64::from(self.ground()) / f64::from(Height::Medium.ground()))
    }

    /// The row that far above the ground, a length as for `fit`.
    fn up(self, length: f64) -> i32 {
        self.ground() - self.fit(length)
    }

    /// A row in the ground, from a number from 0 up to 1.
    fn under(self, share: f64) -> i32 {
        let deep = f64::from(self.rows() - self.ground());
        self.ground() + 1 + (share * (deep - 1.1)) as i32
    }
}

/// Where the agents walk.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scene {
    /// Hills under a blue sky: clouds, flowers and butterflies.
    Meadow,
    /// Cherry trees in bloom below a snowy volcano, and petals on the wind.
    Blossom,
    /// The sea: waves, a sail, palms and a crab.
    Beach,
    /// Snow falling on firs, a snowman and a hut with a smoking chimney.
    Snow,
    /// A crypt: bricks, torches, old things and a bat.
    Crypt,
}

/// The scenes in the order they take turns.
pub const SCENES: [Scene; 5] = [
    Scene::Meadow,
    Scene::Blossom,
    Scene::Beach,
    Scene::Snow,
    Scene::Crypt,
];

impl Scene {
    /// The scene of the `turn`th drawing: each takes its turn, over and over.
    pub fn of_turn(turn: u64) -> Scene {
        SCENES[(turn % SCENES.len() as u64) as usize]
    }

    /// Draws the scene's `f`th frame.
    pub fn draw(self, canvas: &mut Canvas, land: Height, f: i32) {
        match self {
            Scene::Meadow => meadow(canvas, land, f),
            Scene::Blossom => blossom(canvas, land, f),
            Scene::Beach => beach(canvas, land, f),
            Scene::Snow => snow(canvas, land, f),
            Scene::Crypt => crypt(canvas, land, f),
        }
    }

    /// Whether the sun is up.
    pub fn is_day(self) -> bool {
        self.air() != NIGHT
    }

    /// The colour of the air behind the agents.
    pub fn air(self) -> Rgb {
        match self {
            Scene::Meadow => rgb(0x7cc0e8),
            Scene::Blossom => rgb(0xa9c4ea),
            Scene::Beach => rgb(0x2f8fc4),
            Scene::Snow => rgb(0x9dbbd8),
            Scene::Crypt => NIGHT,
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

/// Bricks and flickering torches on the wall, old things on the floor, and a bat passing twice.
fn crypt(canvas: &mut Canvas, land: Height, f: i32) {
    let ground = land.ground();
    for y in (2..ground).step_by(5) {
        for x in (y / 5 % 2 * 6..W).step_by(12) {
            if noise(x.into(), y as u32) < 0.34 {
                canvas.stamp(&["#########.", ".........#", ".........#"], x, y, SLATE);
            }
        }
    }
    let light = land.up(27.8);
    for x in (-5..W).step_by(62) {
        for y in 0..ground {
            let wide = match (y - 3).min(ground - 1 - y) {
                ..=1 => 6,
                2 => 5,
                _ => 4,
            };
            for dx in -wide..=wide {
                let shade = if dx < 1 - wide {
                    0.15
                } else if dx > wide - 3 {
                    0.72
                } else {
                    0.5
                };
                let seam = y % 9 == 4 && wide == 4;
                canvas.dot(x + dx, y, mix(STONE, NIGHT, if seam { 0.8 } else { shade }));
            }
        }
    }
    for (i, x) in (26..W).step_by(62).enumerate() {
        let tall = noise((f >> 1).into(), i as u32) < 0.5;
        for dy in -9..=9_i32 {
            for dx in -9..=9_i32 {
                let distance = f64::from(dx * dx + dy * dy).sqrt();
                if distance < if tall { 6.0 } else { 5.0 } {
                    canvas.tint(x + 2 + dx, light + 2 + dy, AMBER, 0.16);
                } else if distance < 9.0 && (dx + dy) & 1 != 0 {
                    canvas.tint(x + 2 + dx, light + 2 + dy, AMBER, 0.10);
                }
            }
        }
        canvas.stamp(TORCH, x, light, WOOD);
        canvas.stamp(FLAMES[usize::from(tall)], x, light, AMBER);
        canvas.dot(x + 2, light + 3, CREAM);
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
        canvas.stamp(thing, x, ground - up, colour);
    }
    let flown = f64::from(f) / FRAMES as f64 * 2.0 % 1.0;
    let (x, y) = (
        -10.0 + flown * f64::from(W + 20),
        6.0 + 3.0 * (flown * 25.0).sin(),
    );
    canvas.stamp(BATS[(f >> 1 & 1) as usize], round(x), round(y), PLUM);
    for x in 0..W {
        canvas.dot(x, ground, if x % 9 == 8 { NIGHT } else { STONE });
        for y in ground + 2..land.rows() {
            if (x + y) % 4 == 0 {
                canvas.dot(x, y, SLATE);
            }
        }
    }
}

/// A tree with a round crown, taller than the agents: its foot, its height, and the colours of its
/// lit, plain and shaded leaves and of its trunk.
fn tree(
    canvas: &mut Canvas,
    (x, ground): (i32, i32),
    tall: i32,
    [light, plain, shade, trunk]: [Rgb; 4],
) {
    for y in ground - tall / 2..=ground {
        let wide = if y >= ground - 1 { 2 } else { 1 };
        for dx in -wide..=wide {
            canvas.dot(
                x + dx,
                y,
                if dx > 0 {
                    mix(trunk, NIGHT, 0.25)
                } else {
                    trunk
                },
            );
        }
    }
    let r = f64::from(tall) * 0.27;
    let top = f64::from(ground - tall) + r;
    // Tufts of leaves, those in front last.
    let tufts = [
        (0.0, 0.0, 1.0),
        (-1.0, 0.55, 0.85),
        (1.05, 0.6, 0.85),
        (-1.55, 1.15, 0.6),
        (1.6, 1.2, 0.6),
        (0.1, 0.95, 0.95),
    ];
    for (dx, dy, size) in tufts {
        let (cx, cy, size) = (f64::from(x) + dx * r, top + dy * r, size * r);
        for y in round(cy - size)..=round(cy + size) {
            for x in round(cx - size)..=round(cx + size) {
                let (a, b) = ((f64::from(x) - cx) / size, (f64::from(y) - cy) / size);
                if a * a + b * b > 1.0 {
                    continue;
                }
                let sun = -0.45 * a - 0.9 * b + (noise((x * 3 + y * 57).into(), 7) - 0.5) * 0.35;
                let colour = if sun > 0.42 {
                    light
                } else if sun < -0.42 {
                    shade
                } else {
                    plain
                };
                canvas.dot(x, y, colour);
            }
        }
    }
}

/// Draws a picture whose letters name colours; any other letter leaves the pixel alone.
fn paint(canvas: &mut Canvas, rows: &[&str], x: i32, y: i32, colours: &[(u8, Rgb)]) {
    for (y, row) in (y..).zip(rows) {
        for (x, letter) in (x..).zip(row.bytes()) {
            if let Some((_, colour)) = colours.iter().find(|(name, _)| *name == letter) {
                canvas.dot(x, y, *colour);
            }
        }
    }
}

/// A sky from the top row down to `bottom`, in bands that mix where they meet.
fn sky(canvas: &mut Canvas, bottom: i32, bands: &[Rgb]) {
    let tall = f64::from(bottom) / bands.len() as f64;
    for y in 0..bottom {
        let band = (f64::from(y) / tall) as usize;
        let last_row = ((y + 1) as f64 / tall) as usize != band;
        let below = bands[(band + 1).min(bands.len() - 1)];
        for x in 0..W {
            canvas.dot(
                x,
                y,
                if last_row && x % 2 == 0 {
                    below
                } else {
                    bands[band]
                },
            );
        }
    }
}

/// Fills everything from a skyline down to `bottom`; `top` gives the skyline's row at a column.
fn ridge(canvas: &mut Canvas, bottom: i32, colour: Rgb, top: impl Fn(i32) -> i32) {
    for x in 0..W {
        for y in top(x)..bottom {
            canvas.dot(x, y, colour);
        }
    }
}

const CLOUDS: [&[&str]; 2] = [
    &[
        ".........#####...........",
        ".......#########..###....",
        "...###.###############...",
        ".#######################.",
        "#########################",
        "##ss####ssss######sss####",
        ".sssssssssssssssssssssss.",
    ],
    &["...###....", ".######.#.", "##########", ".ssssssss."],
];

/// Two kinds of clouds that take turns, drifting a whole number of times past each other.
fn clouds(canvas: &mut Canvas, land: Height, f: i32, [white, shade]: [Rgb; 2]) {
    let drift = f * 140 / FRAMES as i32;
    for i in -1..5 {
        let x = i * 70 + drift % 140 - 70;
        let kind = i.rem_euclid(2) as usize;
        paint(
            canvas,
            CLOUDS[kind],
            x,
            [3, land.fit(12.0)][kind],
            &[(b'#', white), (b's', shade)],
        );
    }
}

/// The sun, with rays that open and close.
fn sun(canvas: &mut Canvas, f: i32, x: i32, y: i32) {
    for dy in -5..=5_i32 {
        for dx in -5..=5_i32 {
            if dx * dx + dy * dy <= 28 {
                canvas.dot(
                    x + dx,
                    y + dy,
                    if dx * dx + dy * dy <= 11 {
                        CREAM
                    } else {
                        AMBER
                    },
                );
            }
        }
    }
    let reach = 7 + f / 15 % 2;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        canvas.dot(x + dx * reach, y + dy * reach, AMBER);
        canvas.dot(x + dx * (reach + 1), y + dy * (reach + 1), AMBER);
    }
    for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
        canvas.dot(x + dx * (reach - 1), y + dy * (reach - 1), AMBER);
    }
}

/// Things that fall from the top to the ground and start again, swaying: the number, their
/// colours, and how far the wind takes them.
fn falling(canvas: &mut Canvas, land: Height, f: i32, count: i64, colours: &[Rgb], wind: f64) {
    for i in 0..count {
        let time = [120, 180, 90, 180][(i % 4) as usize];
        let fallen = f64::from((f + (noise(i, 71) * 360.0) as i32) % time) / f64::from(time);
        let sway = (fallen * TAU * 2.0 + i as f64).sin() * 2.0;
        let x = noise(i, 72) * f64::from(W + 40) - 20.0 + fallen * wind + sway;
        let y = -1.0 + fallen * f64::from(land.ground() + 3);
        canvas.dot(round(x), round(y), colours[i as usize % colours.len()]);
    }
}

/// Hills under a blue sky, flowers in the grass and two butterflies.
fn meadow(canvas: &mut Canvas, land: Height, f: i32) {
    let ground = land.ground();
    let [far, near, grass, dark, light] =
        [0x7dbf8a, 0x57a862, 0x3f8a4a, 0x2f6d3e, 0x86cf5f].map(rgb);
    sky(
        canvas,
        ground,
        &[0x4a9bd6, 0x63b0e0, 0x7fc3ea, 0xa3d8f0].map(rgb),
    );
    sun(canvas, f, W - 40, land.fit(11.0));
    clouds(canvas, land, f, [rgb(0xf4fafd), rgb(0xc3dff0)]);
    let wave =
        |x: i32, long: f64, late: f64| (f64::from(x) / f64::from(W) * TAU * long + late).sin();
    ridge(canvas, ground, far, |x| {
        land.up(14.5 + 4.2 * wave(x, 2.0, 0.6) + 1.3 * wave(x, 5.0, 0.0))
    });
    let hill = |x: i32| land.up(7.3 + 2.9 * wave(x, 3.0, 2.2) + 1.3 * wave(x, 7.0, 1.0));
    ridge(canvas, ground, near, hill);
    for i in 0..W / 23 {
        let (kind, x) = (
            noise(i.into(), 81),
            i * 23 + (noise(i.into(), 82) * 14.0) as i32,
        );
        if kind < 0.75 {
            let plant = if kind < 0.3 {
                OAK
            } else if kind < 0.55 {
                TREE
            } else {
                BUSH
            };
            let trunk = if kind < 0.55 { WOOD } else { grass };
            // Small, since they stand far away on the hill.
            let foot = hill(x + 3) + 1;
            canvas.stamp(plant, x, foot - 7, if kind < 0.3 { grass } else { dark });
            canvas.stamp(&plant[plant.len() - 2..], x, foot - 1, trunk);
        }
    }
    let leaves = [rgb(0x8fd06a), rgb(0x4d9f50), rgb(0x2f7a48), rgb(0x7a5238)];
    for (x, tall) in [(17, 27.0), (139, 31.0), (262, 25.0)] {
        tree(canvas, (x, ground), land.fit(tall), leaves);
    }
    ridge(canvas, land.rows(), grass, |_| ground);
    for x in 0..W {
        let speck = noise(x.into(), 83);
        if speck < 0.8 {
            canvas.dot(x, ground, light);
        }
        if speck < 0.3 {
            canvas.dot(
                x,
                land.under(speck / 0.3),
                if speck < 0.15 { dark } else { light },
            );
        }
    }
    for i in 0..W / 13 {
        let (x, tall) = (i * 13 + (noise(i.into(), 84) * 9.0) as i32, 2 + i % 2);
        let petals =
            [RED, AMBER, WHITE, rgb(0xff8ac0), rgb(0x8f7be8)][(noise(i.into(), 85) * 5.0) as usize];
        // A breeze bends them all, one after the other.
        let lean = i32::from((f + i * 11) % 90 < 20);
        stem(canvas, (x, ground), tall, dark);
        paint(
            canvas,
            &[".p.", "pcp", ".p."],
            x - 1 + lean,
            ground - tall - 2,
            &[(b'p', petals), (b'c', CREAM)],
        );
    }
    for i in 0..2 {
        let turn = f64::from(f) / FRAMES as f64 * TAU;
        let x = 70.0 + 130.0 * f64::from(i) + 34.0 * (turn + f64::from(i)).sin();
        let y = f64::from(land.up(17.2)) + 4.0 * (turn * 3.0 + f64::from(i) * 2.0).sin();
        let wings: &[&str] = if f / 3 % 2 == 0 {
            &["w.w", "wbw", "w.w"]
        } else {
            &[".w.", ".b.", ".w."]
        };
        let colour = [AMBER, rgb(0xffffff)][i as usize];
        paint(
            canvas,
            wings,
            round(x),
            round(y),
            &[(b'w', colour), (b'b', rgb(0x3a2a30))],
        );
    }
}

/// The stem of a flower, `tall` pixels high.
fn stem(canvas: &mut Canvas, (x, ground): (i32, i32), tall: i32, colour: Rgb) {
    for y in ground - tall..ground {
        canvas.dot(x, y, colour);
    }
}

const CHERRY: &[&str] = &[
    "......lpp.pp.......",
    "...lppppppppppl....",
    "..lpppdpppppppppl..",
    ".lppppppppdppppppp.",
    "lpppppppppppppdpppd",
    "ppdppppppppppppppdd",
    ".ddppdpppppdpppddd.",
    "...dd.ddwdddd.dd...",
    "........ww.w.......",
    ".........www.......",
    ".........ww........",
    ".........ww........",
    ".........ww........",
    "........wwww.......",
];
/// A red gate, `wide` and `tall`, taller than the agents that pass it.
fn torii(canvas: &mut Canvas, (x, ground): (i32, i32), wide: i32, tall: i32) {
    let [red, lit, dark] = [0xd9402f, 0xee6a4c, 0x3b2430].map(rgb);
    let top = ground - tall;
    let mut bar = |from: i32, to: i32, y: i32, colour: Rgb| {
        for x in from..to {
            canvas.dot(x, y, colour);
        }
    };
    for post in [x + 6, x + wide - 9] {
        for y in top + 3..=ground {
            bar(post, post + 3, y, if y > ground - 3 { dark } else { red });
            bar(post, post + 1, y, if y > ground - 3 { dark } else { lit });
        }
    }
    bar(x + wide / 2 - 1, x + wide / 2 + 1, top + 5, red);
    for y in top + 6..top + 9 {
        bar(x + wide / 2 - 1, x + wide / 2 + 1, y, red);
    }
    bar(x + 3, x + wide - 3, top + 9, lit);
    bar(x + 3, x + wide - 3, top + 10, red);
    bar(x, x + 3, top, dark);
    bar(x + wide - 3, x + wide, top, dark);
    bar(x, x + wide, top + 1, dark);
    bar(x + 1, x + wide - 1, top + 2, lit);
    bar(x + 2, x + wide - 2, top + 3, red);
}
const LANTERN: &[&str] = &[
    "..s..", ".sss.", "sssss", ".sys.", ".sys.", "sssss", "..s..", "..s..", ".sss.",
];

/// Cherry trees in bloom, a red gate and stone lanterns, with a snowy volcano far behind.
fn blossom(canvas: &mut Canvas, land: Height, f: i32) {
    let ground = land.ground();
    let [mountain, slope, cap] = [0x7f93c4, 0x6c80b4, 0xf5f3fa].map(rgb);
    let [grass, dark, light] = [0x5f9f62, 0x4a8352, 0x8cc676].map(rgb);
    let pinks = [0xf7bcd2, 0xef96b8, 0xd2759c].map(rgb);
    sky(
        canvas,
        ground,
        &[0x7fa8e0, 0x9dbdea, 0xc3d0ef, 0xf0d3e2].map(rgb),
    );
    // Pinker than the snow on the volcano, which they pass behind.
    clouds(canvas, land, f, [rgb(0xfde3ee), rgb(0xe3cbe4)]);
    // The volcano, steeper towards its flat top, with snow down to a ragged line.
    let half = land.fit(82.0);
    for x in -half..=half {
        let fall = f64::from((x.abs() - 6).max(0)) / f64::from(half - 6);
        let top = land.up(34.4 * (1.0 - fall.powf(0.72)));
        for y in top..ground {
            let snowy = y < land.up(24.5) + (noise(x.div_euclid(3).into(), 91) * 4.0) as i32;
            canvas.dot(
                140 + x,
                y,
                if snowy {
                    cap
                } else if x > 8 {
                    slope
                } else {
                    mountain
                },
            );
        }
    }
    ridge(canvas, ground, mix(grass, rgb(0xc3d0ef), 0.45), |x| {
        land.up(6.0 + 2.1 * (f64::from(x) / f64::from(W) * TAU * 4.0).sin())
    });
    let tree_colours = [
        (b'l', pinks[0]),
        (b'p', pinks[1]),
        (b'd', pinks[2]),
        (b'w', rgb(0x5c3b3f)),
    ];
    // An orchard far away, and three trees near by.
    let far = tree_colours.map(|(name, colour)| (name, mix(colour, rgb(0xc3d0ef), 0.3)));
    for x in [46, 68, 172, 190, 240] {
        paint(canvas, CHERRY, x, ground - 15 - x / 2 % 2, &far);
    }
    for (x, tall) in [(14, 28.0), (112, 31.0), (266, 27.0)] {
        tree(
            canvas,
            (x, ground),
            land.fit(tall),
            [pinks[0], pinks[1], pinks[2], rgb(0x5c3b3f)],
        );
    }
    torii(canvas, (198, ground), 34, land.fit(27.0));
    let glow = if f / 6 % 5 == 0 { CREAM } else { AMBER };
    for x in [186, 239, 84] {
        paint(
            canvas,
            LANTERN,
            x,
            ground - 8,
            &[(b's', rgb(0x7d8494)), (b'y', glow)],
        );
    }
    ridge(canvas, land.rows(), grass, |_| ground);
    for x in 0..W {
        let speck = noise(x.into(), 92);
        canvas.dot(x, ground, if speck < 0.25 { pinks[0] } else { light });
        if speck < 0.4 {
            let y = land.under(noise(x.into(), 93));
            canvas.dot(x, y, if speck < 0.22 { pinks[1] } else { dark });
        }
    }
    falling(
        canvas,
        land,
        f,
        34,
        &[pinks[0], pinks[1], rgb(0xffe3ee)],
        46.0,
    );
}

const PALM: &[&str] = &[
    ".....ggggg....ggggg.....",
    "...ggggggggg.ggggggggg..",
    "..ggg....gggggggg...ggg.",
    ".gg...ggggggggggggg...gg",
    ".g..ggggg.ggggg.ggggg..g",
    "...ggg...ggngggg...ggg..",
    "..ggg...gg.nn.ggg....gg.",
    "..gg...gg.nnn...gg...gg.",
    "..g....g...n.....gg...g.",
    "........................",
];
const PARASOL: &[&str] = &[
    "..........w..........",
    "......rrrwwwrrr......",
    "...wwrrrrwwwrrrrww...",
    "..wwwrrrrwwwrrrrwww..",
    ".wwwrrrrwwwwwrrrrwww.",
    "wwwwrrrrwwwwwrrrrwwww",
    "w..w.rr.rwwwr.rr.w..w",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
    "..........s..........",
];
const CASTLE: &[&str] = &[
    "....r....",
    "....rr...",
    "....s....",
    "s.s.s.s.s",
    "sssssssss",
    "ssdsssdss",
    "ssdsssdss",
];

/// The sea on a sunny day, with a sail far out, palms, a parasol and a crab.
fn beach(canvas: &mut Canvas, land: Height, f: i32) {
    let ground = land.ground();
    let (horizon, shore) = (land.up(19.2), land.up(5.3));
    let [sea, deep, crest] = [0x2f9ccb, 0x2385b8, 0xbfeaf2].map(rgb);
    let [sand, wet, grain] = [0xecd49a, 0xd0b277, 0xf7e7bd].map(rgb);
    sky(
        canvas,
        horizon + 1,
        &[0x46a4e0, 0x68b9e8, 0x97d3f0].map(rgb),
    );
    sun(canvas, f, 44, land.fit(11.0));
    clouds(canvas, land, f, [rgb(0xf6fbfe), rgb(0xcbe6f4)]);
    for y in horizon..shore {
        canvas.row(y, if y < horizon + 5 { deep } else { sea });
    }
    // Crests that slide, the nearer the longer.
    for y in (horizon + 2..shore - 1).step_by(2) {
        let (long, apart) = (2 + (y - horizon) / 3, 20);
        // The crests repeat every four, and slide as far as that in a loop.
        let slide = 4 * apart * f / FRAMES as i32 * if (y - horizon) % 4 == 0 { 1 } else { -1 };
        for i in -5..W / apart + 5 {
            if noise(i.rem_euclid(4).into(), y as u32) < 0.7 {
                let from = i * apart + slide + y * 7 % apart;
                for x in from..from + long {
                    canvas.dot(x, y, if y < horizon + 5 { sea } else { crest });
                }
            }
        }
    }
    let sail = W + 14 - f * (W + 28) / FRAMES as i32;
    let boat = [
        "...w...", "..ww...", ".www.w.", "wwww.ww", "...k...", "hhhhhhh", ".hhhhh.",
    ];
    let hull = [(b'w', WHITE), (b'k', WOOD), (b'h', rgb(0xc2453f))];
    paint(
        canvas,
        &boat,
        sail,
        horizon - 4 + i32::from(f / 20 % 2 == 0),
        &hull,
    );
    for (i, x) in [96.0, 116.0, 206.0].into_iter().enumerate() {
        let turn = f64::from(f) / FRAMES as f64 * TAU + i as f64;
        let (x, y) = (
            round(x + 14.0 * turn.sin()),
            6 + i as i32 * 2 + round(turn.cos()),
        );
        let gull: &[&str] = if (f / 6 + i as i32) % 4 < 2 {
            &["#...#", ".#.#.", "..#.."]
        } else {
            &[".....", "##.##", "..#.."]
        };
        canvas.stamp(gull, x, y, WHITE);
    }
    ridge(canvas, land.rows(), sand, |_| shore);
    // The foam comes up the sand and leaves it wet.
    let reach = |x: i32, late: f64| {
        let tide = (f64::from(f) / 90.0 * TAU - late).sin();
        round(0.8 + 1.1 * tide + 0.7 * (f64::from(x) / 17.0).sin())
    };
    for x in 0..W {
        for y in shore..=shore + reach(x, 0.9).max(0) {
            canvas.dot(x, y, wet);
        }
        let foam = shore - 1 + reach(x, 0.0);
        for y in shore..foam {
            canvas.dot(x, y, sea);
        }
        canvas.dot(x, foam, WHITE);
        if noise(x.into(), 101) < 0.45 {
            let y = land.under(noise(x.into(), 102));
            canvas.dot(
                x,
                y,
                if noise(x.into(), 103) < 0.5 {
                    wet
                } else {
                    grain
                },
            );
        }
    }
    let palm = [
        (b'g', rgb(0x3b9a58)),
        (b'n', rgb(0x6b3f28)),
        (b'w', rgb(0x9a6a43)),
    ];
    for (x, tall) in [(2, 29.0), (150, 33.0), (253, 27.0)] {
        let tall = land.fit(tall);
        let bottom = ground + 1;
        for y in bottom - tall + 8..=bottom {
            let share = f64::from(bottom - y) / f64::from(tall - 8);
            let from = x + 7 + round(4.0 * share.powf(0.7));
            for x in from..from + if y > bottom - 3 { 4 } else { 3 } {
                let ring = (bottom - y) % 4 == 0;
                canvas.dot(x, y, if ring { palm[1].1 } else { palm[2].1 });
            }
        }
        paint(canvas, PALM, x, bottom - tall, &palm);
    }
    paint(
        canvas,
        PARASOL,
        76,
        ground - 17,
        &[(b'r', RED), (b'w', WHITE), (b's', rgb(0x8a6a52))],
    );
    paint(
        canvas,
        CASTLE,
        118,
        ground - 5,
        &[(b's', wet), (b'd', WOOD), (b'r', RED)],
    );
    paint(
        canvas,
        &[".r.r.", "rrrrr", ".rrr."],
        226,
        ground,
        &[(b'r', rgb(0xf08a5a))],
    );
    let walk = f64::from(f) / FRAMES as f64 * TAU * 2.0;
    let crab: &[&str] = if f / 4 % 2 == 0 {
        &["r.....r", ".rkrkr.", "rrrrrrr", "r.r.r.r"]
    } else {
        &["r.....r", "rrkrkrr", ".rrrrr.", ".r.r.r."]
    };
    let shell = [(b'r', rgb(0xd8483a)), (b'k', rgb(0x2a1a22))];
    paint(
        canvas,
        crab,
        round(196.0 + 16.0 * walk.sin()),
        ground - 2,
        &shell,
    );
}

const FIR: &[&str] = &[
    "......w......",
    ".....www.....",
    ".....wgg.....",
    "....wwggg....",
    "...wwwgggg...",
    ".....ggg.....",
    "....wwwgg....",
    "...wwwgggg...",
    "..wwwwggggg..",
    "....ggggg....",
    "...wwwgggg...",
    "..wwwwggggg..",
    ".wwwwwgggggg.",
    ".....kkk.....",
];
const SNOWMAN: &[&str] = &[
    "...kkk...",
    "...kkk...",
    "..kkkkk..",
    "...www...",
    "..wkwkw..",
    "..wwoow..",
    "...www...",
    "..rrrrr..",
    ".wwwwrww.",
    "bwwkwwrwb",
    ".wwwwwww.",
    ".wwkwwww.",
    "..wwwww..",
];
const HUT: &[&str] = &[
    "......................wwww.....",
    "......................kkkk.....",
    "...........wwww.......kkkk.....",
    ".........wwwwwwww.....kkkk.....",
    ".......wwwwwwwwwwww...kkkk.....",
    ".....wwwwwwwwwwwwwwwwwkkkk.....",
    "...wwwwwwwwwwwwwwwwwwwwwww.....",
    ".wwwwwwwwwwwwwwwwwwwwwwwwwwwww.",
    "wwwwwwwwwwwwwwwwwwwwwwwwwwwwwww",
    "wwwwwwwwwwwwwwwwwwwwwwwwwwwwwww",
    "..ddddddddddddddddddddddddddd..",
    "..bbbbbbbbbbbbbbbbbbbbbbbbbbb..",
    "..bbkkkkkkkbbbbbbbbbkkkkkkkbb..",
    "..bbkyykyykbbkkkkkbbkyykyykbb..",
    "..bbkyykyykbbkdddkbbkyykyykbb..",
    "..bbkkkkkkkbbkdddkbbkkkkkkkbb..",
    "..bbkyykyykbbkdddkbbkyykyykbb..",
    "..bbkwwwwwkbbkdydkbbkwwwwwkbb..",
    "..bbbbbbbbbbbkdddkbbbbbbbbbbb..",
    "..ddddddddddbkdddkbdddddddddd..",
    "..bbbbbbbbbbbkdddkbbbbbbbbbbb..",
    "..bbbbbbbbbbbkdddkbbbbbbbbbbb..",
];

/// A fir taller than the agents, snow on the side the wind comes from.
fn big_fir(canvas: &mut Canvas, (x, ground): (i32, i32), tall: i32) {
    let [snow, green, dark, wood] = [0xf4f9fd, 0x3d7468, 0x2c5a55, 0x5a4036].map(rgb);
    let leaves = tall - 3;
    for y in leaves..=tall {
        for dx in -1..=1 {
            canvas.dot(x + dx, ground - tall + y, wood);
        }
    }
    for y in 0..leaves {
        // Four tiers, each wider than the last and starting narrower than that one ended.
        let tier = y * 4 / leaves;
        let within = y - (tier * leaves + 3) / 4;
        let wide = tier * 2 + within * 4 / 5 + i32::from(y > 0);
        for dx in -wide..=wide {
            let ragged = (noise((y * 31 + dx).into(), 115) * 2.0) as i32;
            let colour = if dx < 1 - wide / 3 - ragged {
                snow
            } else if within * 5 > leaves / 4 * 4 {
                dark
            } else {
                green
            };
            canvas.dot(x + dx, ground - tall + y, colour);
        }
    }
}

/// A bright winter day: mountains, firs, a snowman and a hut, in the falling snow.
fn snow(canvas: &mut Canvas, land: Height, f: i32) {
    let ground = land.ground();
    let [drift, shade, far, near] = [0xeaf2fa, 0xbcd2e8, 0x9fb8d6, 0x86a3c8].map(rgb);
    sky(
        canvas,
        ground,
        &[0x6d9cc8, 0x86afd4, 0xa3c3de, 0xc2d8ea].map(rgb),
    );
    // Peaks in two rows, their tops white.
    for (colour, base, tall, apart, late) in [
        (far, land.up(7.9), land.fit(26.0), 74, 10),
        (near, land.up(2.6), land.fit(19.0), 58, -8),
    ] {
        for x in 0..W {
            let i = (x + late).div_euclid(apart);
            let height = tall - (noise(i.into(), 111) * 7.0) as i32;
            let away = ((x + late).rem_euclid(apart) - apart / 2).abs();
            let top = base - height + away * height * 2 / apart;
            for y in top..ground {
                let white = y < base - height + 6 + (noise(x.into(), 112) * 2.0) as i32;
                canvas.dot(x, y, if white { drift } else { colour });
            }
        }
    }
    let hill = |x: i32| land.up(5.3 + 2.0 * (f64::from(x) / f64::from(W) * TAU * 3.0 + 1.0).sin());
    ridge(canvas, ground, shade, hill);
    let fir = [
        (b'w', rgb(0xf4f9fd)),
        (b'g', rgb(0x3d7468)),
        (b'k', rgb(0x5a4036)),
    ];
    // A wood far away, and three firs near by.
    let far = fir.map(|(name, colour)| (name, mix(colour, rgb(0xa3c3de), 0.4)));
    for x in [38, 52, 72, 158, 172, 238] {
        paint(canvas, FIR, x, hill(x + 6) - 12, &far);
    }
    for (x, tall) in [(16, 30.0), (142, 33.0), (264, 28.0)] {
        big_fir(canvas, (x, ground), land.fit(tall));
    }
    let window = if f / 8 % 5 == 0 { CREAM } else { AMBER };
    let hut = [
        (b'w', rgb(0xf4f9fd)),
        (b'b', rgb(0x8a5a3c)),
        (b'k', rgb(0x5d4a4c)),
        (b'd', rgb(0x55352a)),
        (b'y', window),
    ];
    paint(canvas, HUT, 184, ground - 21, &hut);
    for i in 0..4 {
        let age = (f + i * 30) % 120;
        let x = 207 + round(f64::from(age) / 12.0 + (f64::from(age) / 14.0).sin());
        let puff: &[&str] = if age < 50 {
            &["##", "##"]
        } else {
            &[".##.", "####", ".##."]
        };
        canvas.stamp(
            puff,
            x,
            ground - 24 - age / 7,
            mix(rgb(0xe4ebf3), rgb(0x86afd4), f64::from(age) / 130.0),
        );
    }
    let man = [
        (b'w', WHITE),
        (b'k', rgb(0x2b2836)),
        (b'o', rgb(0xf08a3a)),
        (b'r', RED),
        (b'b', WOOD),
    ];
    paint(canvas, SNOWMAN, 104, ground - 12, &man);
    ridge(canvas, land.rows(), drift, |_| ground);
    for x in 0..W {
        if noise(x.into(), 113) < 0.4 {
            canvas.dot(x, land.under(noise(x.into(), 114)), shade);
        }
    }
    falling(canvas, land, f, 60, &[WHITE], 24.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scenes_take_turns() {
        let count = SCENES.len() as u64;
        let turns: Vec<Scene> = (0..count).map(Scene::of_turn).collect();
        assert_eq!(turns, SCENES);
        assert_eq!(Scene::of_turn(count), SCENES[0]);
    }

    #[test]
    fn a_day_starts_again_without_a_jump() {
        let days = SCENES.into_iter().filter(|scene| scene.is_day());
        for (scene, (_, land)) in days.flat_map(|day| HEIGHTS.map(|height| (day, height))) {
            let [first, again] = [0, FRAMES as i32].map(|f| {
                let mut canvas = Canvas::new(W, land.rows(), NIGHT);
                scene.draw(&mut canvas, land, f);
                canvas.dots
            });
            assert!(first == again, "{scene:?}, {land:?}");
        }
    }
}
