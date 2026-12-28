//! The coding agents as tiny pixel-art creatures: a head sixteen pixels wide, a face, something on
//! top, and small parts. Each look is a few rows of letters, one letter per pixel naming a
//! material; light from the top left and a dark rim are added when a look is drawn in a pose.

use crate::canvas::{Rgb, mix, rgb};

/// How one agent looks. Rows are read top to bottom, `.` leaves a pixel empty.
pub struct Look {
    /// The colours of the materials `a b d k g m c`: body, second, joint, glass, glow, trim, accent.
    colours: [u32; 7],
    /// The left half of each row of the head; the right half mirrors it.
    head: &'static [&'static str],
    /// The material of each row of the head, when it is not all body.
    stripes: &'static str,
    /// What stands on the head, centred, and how many of its rows sink into it.
    top: (&'static [&'static str], i32),
    /// Whether the top blinks, like a cursor.
    top_blinks: bool,
    /// Rows laid over the head, and where: ears, goggles.
    over: (i32, i32, &'static [&'static str]),
    /// The material of the round ears and how far they stand out from the head.
    ears: Option<(u8, i32)>,
    /// Whether the face glows on a dark screen, instead of being drawn on the body.
    screen: bool,
    /// Whether the screen's corners are square.
    square: bool,
    /// Half the gap between the eyes.
    gap: i32,
    /// Rows from the head's top to the eyes, when not placed from its bottom.
    eye_row: Option<i32>,
    /// Whether the open eyes are diamonds.
    diamond: bool,
    /// Whether happy eyes are `> <` rather than `^ ^`.
    squint: bool,
    /// Whether a paler muzzle surrounds the mouth.
    muzzle: bool,
    /// Whether it has a beak and wings instead of a mouth and arms.
    bird: bool,
    /// Whether there is a small body with arms under the head.
    torso: bool,
    /// The material of the belly.
    belly: Option<u8>,
    /// The material of the feet, two unless `four_legs`.
    feet: u8,
    /// Whether it walks on four thin legs.
    four_legs: bool,
    /// Whether it hovers instead of walking.
    floats: bool,
    /// The rows of a hovering look's waving hem.
    hem: &'static [&'static str],
    /// Whether it hovers on a flame.
    flame: bool,
    /// Whether pebbles float under it.
    pebbles: bool,
    /// Whether it wears a scarf that trails behind.
    scarf: bool,
    /// Whether it holds up two big hands.
    hands: bool,
    /// Whether its arms are two stubs at the sides of the head.
    stubs: bool,
    /// The material of the tail.
    tail: Option<u8>,
    /// Whether a ring goes round it, like a planet's.
    ring: bool,
}

/// What a look has unless it says otherwise.
const PLAIN: Look = Look {
    colours: [0; 7],
    head: BALL,
    stripes: "",
    top: (&[], 0),
    top_blinks: false,
    over: (0, 0, &[]),
    ears: None,
    screen: false,
    square: false,
    gap: 2,
    eye_row: None,
    diamond: false,
    squint: false,
    muzzle: false,
    bird: false,
    torso: true,
    belly: None,
    feet: b'b',
    four_legs: false,
    floats: false,
    hem: &[],
    flame: false,
    pebbles: false,
    scarf: false,
    hands: false,
    stubs: false,
    tail: None,
    ring: false,
};

const BALL: &[&str] = &[
    "....aaaa", "..aaaaaa", ".aaaaaaa", ".aaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa",
    ".aaaaaaa", "..aaaaaa",
];
const LOAF: &[&str] = &[
    "...aaaaa", ".aaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", ".aaaaaaa",
];
const CUBE: &[&str] = &[
    "..aaaaaa", ".aaaaaaa", ".aaaaaaa", ".aaaaaaa", ".aaaaaaa", ".aaaaaaa", ".aaaaaaa", ".aaaaaaa",
    ".aaaaaaa", "..aaaaaa",
];
const TALL: &[&str] = &[
    "...aaaaa", "..aaaaaa", "..aaaaaa", "..aaaaaa", "..aaaaaa", "..aaaaaa", "..aaaaaa", "..aaaaaa",
    "..aaaaaa", "..aaaaaa", "...aaaaa",
];
const DOME: &[&str] = &[
    "....aaaa", "..aaaaaa", ".aaaaaaa", ".aaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa", "aaaaaaaa",
    "aaaaaaaa", "aaaaaaaa",
];
const BLOCK: &[&str] = &["..aaaaaa"; 8];
const STAR: &[&str] = &[
    ".......a", ".......a", "......aa", ".....aaa", "....aaaa", "..aaaaaa", "aaaaaaaa", "aaaaaaaa",
    "..aaaaaa", "...aaaaa", "....aaaa", ".....aaa", "......aa", ".......a",
];

const SPARK: &[&str] = &[".g.", "ggg", ".g."];

pub static CLAUDE: Look = Look {
    colours: [
        0xd97757, 0xf0e4d3, 0x8a5a48, 0x54342b, 0xffd9a0, 0xc9b7a6, 0xff8a8a,
    ],
    head: BLOCK,
    torso: false,
    four_legs: true,
    stubs: true,
    feet: b'a',
    eye_row: Some(2),
    top: (SPARK, 0),
    ..PLAIN
};
pub static CODEX: Look = Look {
    colours: [
        0xe9edf4, 0x8fa2ff, 0x5d6880, 0x2c3350, 0xb4c8ff, 0xa7b1c4, 0xff8fb8,
    ],
    screen: true,
    squint: true,
    ears: Some((b'b', 1)),
    top: (&["bb", "bb", "d."], 0),
    ..PLAIN
};
pub static COPILOT: Look = Look {
    colours: [
        0xa06bf0, 0x5b4a8c, 0x4d4668, 0x1f3a48, 0x5ff2d0, 0xb9b4d6, 0xf778ba,
    ],
    screen: true,
    floats: true,
    flame: true,
    scarf: true,
    ears: Some((b'c', 1)),
    over: (2, 0, &[".ccc....ccc.", "ckgcccccckgc", ".ccc....ccc."]),
    ..PLAIN
};
pub static CURSOR: Look = Look {
    colours: [
        0x8b8d95, 0xdcdde2, 0x55575f, 0x34363d, 0xffffff, 0xa9abb3, 0xf2a3b5,
    ],
    head: CUBE,
    screen: true,
    top: (&["g....", "gg...", "ggg..", "gggg.", "gg...", "..g.."], 1),
    ..PLAIN
};
pub static GEMINI: Look = Look {
    colours: [
        0x4f8df9, 0x9a78e8, 0x55608f, 0x223066, 0xffe9f4, 0xa8b9ec, 0xff86b4,
    ],
    head: STAR,
    stripes: "aaaaaaaabbcccc",
    torso: false,
    floats: true,
    gap: 1,
    eye_row: Some(5),
    ..PLAIN
};
pub static DEVIN: Look = Look {
    colours: [
        0x3f78dc, 0x21c19a, 0x4a5a80, 0x1d2c50, 0x9ff0dc, 0xa5b9e0, 0xff93b8,
    ],
    screen: true,
    ears: Some((b'b', 1)),
    top: (&["..bb..", "..bb..", "aa..cc", "aa..cc"], 0),
    ..PLAIN
};
pub static JULES: Look = Look {
    colours: [
        0x8b72ea, 0xb7a4ff, 0x5b4d92, 0x2b2150, 0xfff3c9, 0xc3b8ea, 0xff8fc0,
    ],
    head: DOME,
    torso: false,
    floats: true,
    hem: &["aa.aa.aaaa.aa.aa", "bb.b...bb...b.bb", "b..b...b....b..b"],
    ears: Some((b'b', 1)),
    ..PLAIN
};
pub static OPENCODE: Look = Look {
    colours: [
        0xb9b6b2, 0x6f6b68, 0x57534f, 0x2b2927, 0xfdfbf7, 0xa39f9b, 0xf4a6a0,
    ],
    head: TALL,
    screen: true,
    square: true,
    gap: 1,
    top: (&["ggg", "ggg"], 0),
    top_blinks: true,
    ..PLAIN
};
pub static AMP: Look = Look {
    colours: [
        0xf34e3f, 0xffb3a3, 0x8c4038, 0x4a1c18, 0xfff0c2, 0xd9aaa2, 0xff9fb0,
    ],
    screen: true,
    ears: Some((b'b', 1)),
    top: (&["..gg", ".gg.", "gggg", ".gg.", ".g.."], 1),
    ..PLAIN
};
pub static CLINE: Look = Look {
    colours: [
        0x8f96b0, 0x9da3b8, 0xc9cfe2, 0x14151b, 0xffffff, 0xa4a9ba, 0xf59bb0,
    ],
    head: CUBE,
    ears: Some((b'a', 0)),
    top: (&[".aa.", "aaaa", ".dd."], 0),
    ..PLAIN
};
pub static ROO_CODE: Look = Look {
    colours: [
        0xc8925a, 0xf1d6ae, 0x805c3a, 0x3c2716, 0xfff2d8, 0xcbb291, 0xf79a9a,
    ],
    tail: Some(b'a'),
    belly: Some(b'b'),
    over: (
        2,
        -6,
        &[
            ".aa......aa.",
            "aca......aca",
            "aca......aca",
            "aca......aca",
            "aca......aca",
            "aaa......aaa",
            ".aa......aa.",
        ],
    ),
    ..PLAIN
};
pub static KILO_CODE: Look = Look {
    colours: [
        0xf4e04d, 0xa89f6a, 0x6b673f, 0x2b2a1c, 0xfffbd0, 0xb9b48a, 0xff9d9d,
    ],
    head: CUBE,
    screen: true,
    ears: Some((b'b', 0)),
    top: (&[".bbbbbb.", "bb....bb", "b......b"], 0),
    ..PLAIN
};
pub static WINDSURF: Look = Look {
    colours: [
        0x2fc4b2, 0xdffaf5, 0x3b7a74, 0x0f3a3a, 0xf4fffd, 0x9ed6cf, 0xff8f9c,
    ],
    stripes: "aaaaaaaabb",
    top: (&[".dc....", ".dcc...", ".dccc..", ".dcccc.", ".d....."], 0),
    ..PLAIN
};
pub static GOOSE: Look = Look {
    colours: [
        0xf3f1ec, 0xcfd3da, 0x7b7f88, 0x23252c, 0xffffff, 0xff9c4a, 0xff9db4,
    ],
    bird: true,
    feet: b'm',
    eye_row: Some(3),
    top: (&[".a.a", "..aa"], 0),
    ..PLAIN
};
pub static AIDER: Look = Look {
    colours: [
        0x3fbf5e, 0xeafbe9, 0x3b6b48, 0x123a20, 0xb8ffb0, 0xa6cfae, 0xff8a96,
    ],
    screen: true,
    ears: Some((b'b', 1)),
    top: (&[".bbbbbb.", "bbbccbbb", "bbccccbb", "bbbccbbb"], 1),
    ..PLAIN
};
pub static KIRO: Look = Look {
    colours: [
        0xf1eaff, 0xc9adff, 0x7a5fb0, 0x2c1750, 0xffffff, 0xc7b5ea, 0xff9fd0,
    ],
    head: DOME,
    torso: false,
    floats: true,
    hem: &["aaaaaaaaaaaaaaaa", "aaa.aaaaaa.aaaaa", ".a...aa.a...aa.."],
    gap: 1,
    eye_row: Some(3),
    ..PLAIN
};
pub static JUNIE: Look = Look {
    colours: [
        0x5fdc6b, 0x2f9e44, 0x3e7a47, 0x143a1c, 0xfbffe6, 0xa8d8ad, 0xff93a4,
    ],
    top: (&["bb...bb", "bbb.bbb", ".bbdbb.", "...d..."], 0),
    ..PLAIN
};
pub static OPENHANDS: Look = Look {
    colours: [
        0xffe98a, 0xfff6c8, 0x8c7c3c, 0x3a3116, 0xffffff, 0xcfc59a, 0xff9c8f,
    ],
    head: LOAF,
    hands: true,
    ..PLAIN
};
pub static QWEN_CODE: Look = Look {
    colours: [
        0x6a63f0, 0xc9c6ff, 0x4c4994, 0x1d1b56, 0xffffff, 0xaeb0ea, 0xff9ac6,
    ],
    muzzle: true,
    top: (SPARK, 0),
    over: (
        0,
        -2,
        &[
            ".aa..........aa.",
            "acca........acca",
            "acca........acca",
            "aaa..........aaa",
        ],
    ),
    ..PLAIN
};
pub static ANTIGRAVITY: Look = Look {
    colours: [
        0x3f8bff, 0x2fbf72, 0x66708a, 0x1b2c50, 0xffffff, 0xffd640, 0xff6a5e,
    ],
    head: DOME,
    stripes: "cmbaaaaaaa",
    torso: false,
    floats: true,
    screen: true,
    ears: Some((b'a', 1)),
    hem: &["bbbb........bbbb", "bbb..........bbb", "bb............bb"],
    pebbles: true,
    ..PLAIN
};
pub static DROID: Look = Look {
    colours: [
        0xe8e2d8, 0xef7b3a, 0x6f675e, 0x2c2723, 0xffd2a8, 0xb5ada2, 0xff9a8a,
    ],
    head: DOME,
    stripes: "aaaaaaaaab",
    screen: true,
    top: (&[".bb", ".d.", ".d."], 0),
    ..PLAIN
};
pub static REPLIT: Look = Look {
    colours: [
        0xff7a2e, 0xffd2ac, 0x8e4a22, 0x43200c, 0xfff3e2, 0xdcb193, 0xff9c9c,
    ],
    head: CUBE,
    ears: Some((b'b', 0)),
    top: (&["bbb.ccc", "bbb.ccc", "bbb.ccc"], 1),
    ..PLAIN
};
pub static TRAE: Look = Look {
    colours: [
        0x32e58a, 0x1c8f58, 0x35694f, 0x0e2b1e, 0xc9ffe4, 0x9bd6b8, 0xff96ac,
    ],
    head: CUBE,
    screen: true,
    square: true,
    diamond: true,
    top: (&[".g.", "ggg", ".g.", ".d."], 0),
    ..PLAIN
};
pub static GROK: Look = Look {
    colours: [
        0x8d9099, 0xe6e7ea, 0x4a4b50, 0x1c1d20, 0xffffff, 0xa9abb1, 0xf3a0b2,
    ],
    screen: true,
    ring: true,
    ..PLAIN
};
pub static MISTRAL: Look = Look {
    colours: [
        0xff8a1f, 0xf2541b, 0x8a4a20, 0x40200d, 0xfff1cf, 0xffc02e, 0xff8f9b,
    ],
    stripes: "mmmaaaaabb",
    tail: Some(b'b'),
    over: (
        1,
        -3,
        &[
            "m............m",
            "mm..........mm",
            "mcm........mcm",
            "mmmm......mmmm",
        ],
    ),
    ..PLAIN
};
pub static KIMI: Look = Look {
    colours: [
        0x5a6ca4, 0x2f8cff, 0x3b4566, 0x151d38, 0xfff3bf, 0x9caad0, 0xff9dbb,
    ],
    screen: true,
    ears: Some((b'b', 1)),
    top: (&[".gg..", "gg...", "gg..g", ".ggg.", "..d.."], 0),
    ..PLAIN
};
pub static PI: Look = Look {
    colours: [
        0xefe3cf, 0xc48a5a, 0x7d6a58, 0x2c2420, 0xffe7b8, 0xbfae9b, 0xff9a94,
    ],
    head: LOAF,
    screen: true,
    ears: Some((b'b', 1)),
    top: (&[".ggggg", "g.g.g.", "..g.g.", "..g.gg"], 0),
    ..PLAIN
};

/// What the eyes and the mouth do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Eyes {
    Open,
    Shut,
    /// Smiling eyes over a closed mouth.
    Content,
    /// Smiling eyes over an open mouth.
    Happy,
    Hearts,
    Wide,
    /// Crossed eyes, as after a fall.
    Dizzy,
    /// Shut eyes over an open mouth.
    Yawn,
}

/// Which arms are up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arms {
    Down,
    One,
    Both,
}

/// How a look stands in one frame. It faces right; `band` mirrors it to face left.
pub struct Pose {
    /// How far the face is turned: 2 to the side, as when walking, 0 facing out, and 1 or -1 for a
    /// glance ahead or behind.
    pub turn: i32,
    /// The quarter of the walk cycle, 0 through 3; 0 stands still.
    pub step: usize,
    /// How many pixels the body sinks onto its feet.
    pub crouch: i32,
    pub eyes: Eyes,
    pub arms: Arms,
    /// The frame number modulo 8, which drives hovering, tails, wings and flames.
    pub tick: usize,
}

/// A look drawn in a pose.
pub struct Sprite {
    /// Pixels as (x, y, colour): x runs over the head from 0 to 15, y is negative above the ground.
    pub dots: Vec<(i32, i32, Rgb)>,
    /// The y of the highest row of the head or of what stands on it.
    pub top: i32,
    /// Where the mouth is.
    pub mouth: (i32, i32),
}

/// Columns of the drawing grid, and how many of them lie left of the head.
const COLUMNS: i32 = 30;
const LEFT: i32 = 7;
/// Rows of the drawing grid, all above the ground.
const ROWS: i32 = 32;

/// The materials of a pose's pixels, 0 where there is nothing.
struct Grid([[u8; COLUMNS as usize]; ROWS as usize]);

impl Grid {
    fn at(&self, x: i32, y: i32) -> u8 {
        let (column, row) = (x + LEFT, y + ROWS);
        if (0..COLUMNS).contains(&column) && (0..ROWS).contains(&row) {
            self.0[row as usize][column as usize]
        } else {
            0
        }
    }

    fn put(&mut self, x: i32, y: i32, material: u8) {
        let (column, row) = (x + LEFT, y + ROWS);
        if material != b'.' && (0..COLUMNS).contains(&column) && (0..ROWS).contains(&row) {
            self.0[row as usize][column as usize] = material;
        }
    }

    fn stamp(&mut self, x: i32, y: i32, rows: &[&str]) {
        for (j, row) in (y..).zip(rows) {
            for (i, material) in (x..).zip(row.bytes()) {
                self.put(i, j, material);
            }
        }
    }

    /// Puts a pixel of the face, which never reaches past the head or onto its last column.
    fn put_face(&mut self, x: i32, y: i32, material: u8, head_top: i32) {
        if y >= head_top && self.at(x, y) != 0 && self.at(x + 1, y) != 0 {
            self.put(x, y, material);
        }
    }
}

/// Draws a look in a pose.
pub fn draw(look: &Look, pose: &Pose) -> Sprite {
    let mut grid = Grid([[0; COLUMNS as usize]; ROWS as usize]);
    let tick = pose.tick;
    let slide = pose.turn;
    // The left arm and the right one.
    let raised = (pose.arms == Arms::Both, pose.arms != Arms::Down);
    let side = pose.turn == 2;
    let bob = (pose.step % 2) as i32;
    // The body sinks onto its feet first; then the head sinks onto the body.
    let sink = pose.crouch.min(2);
    let torso = if look.torso {
        (4 - pose.crouch).clamp(0, 2)
    } else {
        0
    };
    let head_rows = look.head.len() as i32;
    // The bottom of the body, and the top of the head.
    let base = if look.floats {
        let room = if !look.hem.is_empty() {
            3
        } else if look.flame {
            2
        } else {
            0
        };
        sink - 2 - [0, 1, 1, 0][tick & 3] - room
    } else {
        sink - 2 - bob
    };
    let head_top = base - torso - head_rows;

    if let Some(tail) = look.tail {
        let up = if tick & 2 != 0 { 1 } else { 0 };
        for (x, y) in [(up, 0), (0, 1), (1, 1), (1, 2), (2, 2), (3, 2), (4, 2)] {
            grid.put(x - 3, base - 3 + y, tail);
        }
    }
    let (top, sunk) = look.top;
    if !top.is_empty() && !(look.top_blinks && tick & 4 != 0) {
        let x = (17 - top[0].len() as i32) / 2 - i32::from(side);
        grid.stamp(x, head_top - top.len() as i32 + sunk, top);
    }
    if look.ring {
        // The ends that pass behind the head; the front is drawn last.
        let y = base - torso - 3;
        for x in [-3, -2, -1, 16, 17, 18] {
            grid.put(x, y - 1, b'b');
        }
        grid.put(-4, y, b'b');
        grid.put(19, y, b'b');
    }
    if let Some((ears, out)) = look.ears {
        for y in head_top + 4..head_top + 7 {
            grid.put(-out, y, ears);
            grid.put(15 + out, y, ears);
        }
    }
    if look.torso {
        for y in base - torso..base {
            for x in 4..12 {
                let on_belly = (6 + slide..10 + slide).contains(&x);
                grid.put(x, y, look.belly.filter(|_| on_belly).unwrap_or(b'a'));
            }
        }
        if !look.hands && !look.bird {
            for (x, up, swing) in [(2, raised.0, 3), (12, raised.1, 1)] {
                let y = base - 1 - i32::from(pose.step == swing);
                if !up {
                    grid.put(x, y, b'a');
                    grid.put(x + 1, y, b'a');
                }
            }
        }
    }
    if look.floats {
        let wave = (tick >> 1 & 1) as i32;
        for (j, row) in (0..).zip(look.hem) {
            grid.stamp(if j > 1 { wave } else { 0 }, base + j, &[row]);
        }
        if look.flame {
            let tip = if tick & 1 != 0 { ".g.." } else { "..g." };
            grid.stamp(6, base, &["mmmm", ".gg.", tip]);
        }
    } else {
        let (legs, width): (&[i32], i32) = if look.four_legs {
            (&[2, 5, 9, 12], 2)
        } else {
            (&[4, 9], 3)
        };
        for (i, &x) in legs.iter().enumerate() {
            let lift = i32::from(pose.step == if i % 2 == 1 { 1 } else { 3 });
            // A planted foot stretches down to the ground while the body is up.
            for j in 0..2 + if lift == 1 { 0 } else { bob } {
                for k in 0..width {
                    let ahead = if side { lift } else { 0 };
                    grid.put(x + k + ahead, -1 - j - lift, look.feet);
                }
            }
        }
    }
    if look.bird {
        let flap = match (pose.arms, tick & 1) {
            (Arms::Down, _) => 0,
            (_, 1) => -3,
            _ => -1,
        };
        grid.stamp(-1, head_top + 5 + flap, &[".bb", "bbb", ".bb", "..b"]);
        grid.stamp(14, head_top + 5 + flap, &["bb.", "bbb", "bb.", "b.."]);
    }
    for (j, row) in look.head.iter().enumerate() {
        let stripe = look.stripes.as_bytes().get(j).copied().unwrap_or(b'a');
        for (i, cell) in (0..).zip(row.bytes().chain(row.bytes().rev())) {
            if cell != b'.' {
                grid.put(i, head_top + j as i32, stripe);
            }
        }
    }
    if look.stubs {
        for (x, up) in [(0, raised.0), (14, raised.1)] {
            let y = head_top + if up { 0 } else { 3 };
            grid.stamp(x, y, &["aa", "aa"]);
        }
    } else if !look.hands && !look.bird {
        // A raised hand shows beside the head.
        let y = head_top + head_rows - 4;
        let edge = look.head[look.head.len() - 4].bytes();
        let edge = edge.take_while(|&cell| cell == b'.').count() as i32;
        for (x, up) in [(edge - 2, raised.0), (16 - edge, raised.1)] {
            if up {
                grid.stamp(x, y - 1, &["aa", "aa", "aa"]);
            }
        }
    }
    let (x, y, over) = look.over;
    grid.stamp(x + i32::from(side && look.floats), head_top + y, over);
    if look.hands {
        let drop = match (pose.arms, pose.eyes) {
            (Arms::Down, Eyes::Shut) => 3,
            (Arms::Down, _) => 0,
            _ if tick & 2 != 0 => -1,
            _ => 0,
        };
        grid.stamp(
            -5,
            head_top - 3 + drop,
            &["b.b.b.", "b.b.b.", "bbbbbb", ".bbbb.", "..aaa.", "...aaa"],
        );
        grid.stamp(
            15,
            head_top - 3 + drop,
            &[".b.b.b", ".b.b.b", "bbbbbb", ".bbbb.", ".aaa..", "aaa..."],
        );
    }
    if look.scarf {
        grid.stamp(3, base - 2, &["cccccccccc"]);
        grid.stamp(-2, base - 2 + (tick & 1) as i32, &[".cccc", "cc..."]);
    }
    let mouth = draw_face(&mut grid, look, pose, head_top, slide);
    if look.ring {
        let y = base - torso - 2;
        for x in -3..19 {
            grid.put(x, if (1..15).contains(&x) { y } else { y - 1 }, b'b');
        }
    }
    if look.pebbles {
        for (x, late) in [(2, 0), (8, 3), (13, 5)] {
            let rise = (tick + late) % 8;
            if rise < 7 {
                grid.put(x, -1 - (rise >> 1) as i32, b'd');
            }
        }
    }

    let over_rows = if over.is_empty() { 0 } else { -y };
    let above = (top.len() as i32 - sunk)
        .max(over_rows)
        .max(if look.hands { 4 } else { 0 });
    Sprite {
        dots: shade(&grid, look, head_top),
        top: head_top - above,
        mouth,
    }
}

/// Draws the screen, eyes, cheeks and mouth, slid to the side when the look is turned. Returns
/// where the mouth is.
fn draw_face(grid: &mut Grid, look: &Look, pose: &Pose, head_top: i32, slide: i32) -> (i32, i32) {
    let eye_top = head_top + look.eye_row.unwrap_or(look.head.len() as i32 - 6);
    let (left, right) = (6 - look.gap + slide, 8 + look.gap + slide);
    if look.screen {
        let half = look.gap + 4;
        for y in 0..7 {
            for x in 0..half * 2 {
                let corner = (y == 0 || y == 6) && (x == 0 || x == half * 2 - 1);
                if look.square || !corner {
                    grid.put_face(8 - half + x + slide, eye_top - 1 + y, b'k', head_top);
                }
            }
        }
    }
    if look.muzzle {
        grid.stamp(5 + slide, eye_top + 2, &[".bbbb.", "bbbbbb", ".bbbb."]);
    }
    // `x` is the eyes' own colour: the glow on a screen, dark on the body.
    let ink = |cell: u8| match cell {
        b'x' if look.screen => b'g',
        b'x' => b'K',
        other => other,
    };
    let (rows, out): ([&str; 3], i32) = match pose.eyes {
        Eyes::Shut | Eyes::Yawn => (["..", "..", "xx"], 0),
        Eyes::Dizzy => (["x.x", ".x.", "x.x"], -1),
        Eyes::Happy | Eyes::Content if look.squint => (["x..", ".x.", "x.."], -1),
        Eyes::Happy | Eyes::Content => (["...", ".x.", "x.x"], -1),
        Eyes::Hearts => (["H.H", "HHH", ".H."], -1),
        Eyes::Wide => (["xx", "xW", "xx"], 0),
        Eyes::Open if look.diamond => ([".x.", "xxx", ".x."], -1),
        Eyes::Open => (["Wx", "xx", "xx"], 0),
    };
    let mirrored = matches!(pose.eyes, Eyes::Happy | Eyes::Content) && look.squint;
    for (y, row) in (eye_top..).zip(rows) {
        for (i, cell) in row.bytes().enumerate() {
            let other = if mirrored {
                row.as_bytes()[row.len() - 1 - i]
            } else {
                cell
            };
            grid.put_face(left + i as i32 + out, y, ink(cell), head_top);
            grid.put_face(right + i as i32, y, ink(other), head_top);
        }
    }
    for x in [left - 2, left - 1, right + 2, right + 3] {
        grid.put_face(x, eye_top + 3, b'P', head_top);
    }
    if look.bird {
        let honk = pose.eyes == Eyes::Happy && pose.tick & 1 != 0;
        let (x, beak): (i32, &[&str]) = match (pose.turn == 2, honk) {
            (true, true) => (13, &["mmmm.", "KK...", "mmm.."]),
            (true, false) => (13, &["mmmm.", "mmmmm"]),
            (false, true) => (6, &["mmmm", ".KK.", ".mm."]),
            (false, false) => (6, &["mmmm", ".mm."]),
        };
        grid.stamp(x, eye_top + 2, beak);
        return (x + 2, eye_top + 3);
    }
    let mouth: &[u8] = match pose.eyes {
        Eyes::Happy | Eyes::Hearts | Eyes::Yawn => b"xH",
        Eyes::Wide => b"xx",
        _ => b"x",
    };
    for (y, &cell) in (eye_top + 3..).zip(mouth) {
        for x in [7, 8] {
            grid.put_face(x + slide, y, ink(cell), head_top);
        }
    }
    (7 + slide, eye_top + 3)
}

/// Colours the grid: light from the top left, shade at the bottom right, and a dark rim.
fn shade(grid: &Grid, look: &Look, head_top: i32) -> Vec<(i32, i32, Rgb)> {
    let colours = look.colours.map(rgb);
    let body = colours[0];
    let rim = mix(body, [8, 6, 16], 0.80);
    // Pink hearts would drown on a red or orange body.
    let heart = if !look.screen && body[0] > 195 && body[2] < 120 {
        [158, 12, 66]
    } else {
        [255, 78, 122]
    };
    let flat = |material: u8| match material {
        b'K' => Some([26, 16, 34]),
        b'W' => Some([255, 255, 255]),
        b'P' => Some([255, 128, 160]),
        b'H' => Some(heart),
        _ => None,
    };
    let mut dots = Vec::new();
    for y in -ROWS..0 {
        for x in -LEFT..COLUMNS - LEFT {
            let material = grid.at(x, y);
            if material == 0 {
                let touches = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(i, j)| grid.at(x + i, y + j) != 0);
                if touches {
                    dots.push((x, y, rim));
                }
                continue;
            }
            if let Some(colour) = flat(material) {
                dots.push((x, y, colour));
                continue;
            }
            let index = b"abdkgmc".iter().position(|&m| m == material);
            let colour = colours[index.expect("every look uses known materials")];
            let same = |i: i32, j: i32| {
                let other = grid.at(x + i, y + j);
                other == material || flat(other).is_some()
            };
            let lit = (!same(0, -1) && x < 11) || (!same(-1, 0) && y < head_top + 5);
            let edge = [(1, 0), (0, 1), (1, 1)]
                .iter()
                .any(|(i, j)| grid.at(x + i, y + j) == 0);
            dots.push((
                x,
                y,
                match material {
                    b'k' | b'g' => colour,
                    _ if edge => mix(colour, [38, 20, 74], 0.36),
                    _ if lit => mix(colour, [255, 246, 220], 0.42),
                    _ => colour,
                },
            ));
        }
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::AGENTS;

    #[test]
    fn every_agent_is_drawn_in_every_pose() {
        use Eyes::{Content, Dizzy, Happy, Hearts, Open, Shut, Wide, Yawn};
        for agent in &AGENTS {
            for eyes in [Open, Shut, Content, Happy, Hearts, Wide, Dizzy, Yawn] {
                for (turn, step, crouch, arms) in [
                    (0, 0, 0, Arms::Down),
                    (2, 1, 0, Arms::Down),
                    (-1, 0, 2, Arms::One),
                    (1, 0, 4, Arms::Both),
                ] {
                    let pose = Pose {
                        turn,
                        step,
                        crouch,
                        eyes,
                        arms,
                        tick: step + 3,
                    };
                    let sprite = draw(agent.look, &pose);
                    assert!(sprite.dots.len() > 100, "{} is nearly empty", agent.id);
                    assert!(
                        sprite.dots.iter().all(|&(_, y, _)| y < 0),
                        "{} sinks",
                        agent.id
                    );
                    assert!(sprite.top >= -22, "{} is too tall", agent.id);
                }
            }
        }
    }
}
