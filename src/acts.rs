//! What the agents do when they stop: little scenes, alone or in twos, written frame by frame. A
//! cue says how an agent stands; `draw_props` adds what floats, falls or is held around it.

use crate::canvas::{Canvas, Rgb, mix, rgb, round};
use crate::scenes::{AMBER, BLUE, CREAM, GREEN, RED, STONE, WHITE};
use crate::sprites::{Arms, Eyes};
use std::f64::consts::TAU;

/// GitHub's colour for a merged pull request, which is what the agents eat.
const MERGED: Rgb = rgb(0x8957e5);
const PINK: Rgb = rgb(0xff8ac0);
const ICE: Rgb = rgb(0xaad6ff);
const PAPER: Rgb = rgb(0xeceaf4);
const INK: Rgb = rgb(0x2a2438);

/// Something an agent stops to do.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Act {
    /// Stands, facing out.
    Rest,
    /// Looks behind, then ahead.
    Look,
    /// Two joyful jumps.
    Hop,
    /// Greets whoever reads the page.
    Wave,
    /// Dances to its own beat.
    Dance,
    /// Sings, swaying.
    Sing,
    /// Thinks, thinks, and has it.
    Idea,
    /// Types on a tiny laptop until the checks pass.
    Code,
    /// Blows a bubble that pops.
    Gum,
    /// Trips, sees stars, and shakes it off.
    Trip,
    /// Yawns, dozes off, and wakes with a start.
    Sleep,
    /// Sends hearts to whoever reads the page.
    Love,
    /// Catches a merged pull request and munches it.
    Eat,
    /// Dreams of a pull request it has not had for a while.
    Crave,
    /// Plays its side of a scene for two.
    Duet(Duet, Side),
}

/// A scene for two.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Duet {
    /// They jump and clap in the air.
    HighFive,
    /// They hold each other while a heart grows.
    Hug,
    /// One asks, the other answers, both laugh.
    Chat,
    /// They toss a ball back and forth.
    Ball,
    /// They dance together.
    Waltz,
    /// One hands over a present; the other opens it.
    Gift,
    /// One sneaks up and startles the other; both laugh.
    Boo,
}

/// Which of the two an agent plays: the one on the left faces right.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side {
    Left,
    Right,
}

/// Every scene for two.
pub const DUETS: [Duet; 7] = [
    Duet::HighFive,
    Duet::Hug,
    Duet::Chat,
    Duet::Ball,
    Duet::Waltz,
    Duet::Gift,
    Duet::Boo,
];

impl Duet {
    /// How far apart the two stand, left edge to left edge.
    pub fn distance(self) -> i32 {
        match self {
            Duet::HighFive | Duet::Hug => 22,
            Duet::Waltz => 26,
            Duet::Boo => 28,
            Duet::Gift => 32,
            Duet::Chat => 36,
            Duet::Ball => 46,
        }
    }
}

impl Act {
    /// How many frames it lasts; a rest lasts as long as it has to.
    pub fn frames(self) -> i32 {
        match self {
            Act::Rest => 1,
            Act::Hop => 20,
            Act::Wave => 26,
            Act::Look => 28,
            Act::Love => 36,
            Act::Dance | Act::Sing | Act::Gum => 40,
            Act::Idea => 44,
            Act::Trip => 46,
            Act::Crave => 52,
            Act::Eat => 62,
            Act::Code => 72,
            Act::Sleep => 78,
            Act::Duet(duet, _) => match duet {
                Duet::HighFive => 36,
                Duet::Hug | Duet::Boo => 48,
                Duet::Waltz => 50,
                Duet::Gift => 64,
                Duet::Chat | Duet::Ball => 72,
            },
        }
    }
}

/// How an agent stands in one frame of an act.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cue {
    pub eyes: Eyes,
    pub arms: Arms,
    /// How far the face is turned, as in `sprites::Pose`.
    pub turn: i32,
    /// How many pixels the body sinks.
    pub crouch: i32,
    /// How high off the ground it is.
    pub height: i32,
    /// How far it has moved the way it faces.
    pub shift: i32,
}

/// A jump that starts `i` frames ago: how far the body crouches, and how high it is.
fn jump(i: i32) -> (i32, i32) {
    const JUMP: [(i32, i32); 9] = [
        (1, 0),
        (2, 0),
        (0, 2),
        (0, 4),
        (0, 5),
        (0, 4),
        (0, 2),
        (2, 0),
        (1, 0),
    ];
    let frame = usize::try_from(i).ok();
    frame.and_then(|i| JUMP.get(i)).copied().unwrap_or((0, 0))
}

/// The `i`th frame of an act.
pub fn cue(act: Act, i: i32) -> Cue {
    let mut cue = Cue {
        eyes: Eyes::Open,
        arms: Arms::Down,
        turn: 0,
        crouch: 0,
        height: 0,
        shift: 0,
    };
    // Whether the `n`-frame beat now playing is an odd one.
    let odd = |n: i32| i / n % 2 == 1;
    let munch = |on: bool| if on { Eyes::Happy } else { Eyes::Content };
    match act {
        Act::Rest => {}
        Act::Look => {
            const TURNS: [i32; 14] = [0, -1, -1, -1, -1, -1, 0, 1, 1, 1, 1, 1, 0, 0];
            cue.turn = TURNS[(i / 2 % 14) as usize];
            cue.eyes = if i / 2 == 6 { Eyes::Shut } else { Eyes::Open };
        }
        Act::Hop => {
            (cue.crouch, cue.height) = jump(i % 10);
            cue.eyes = Eyes::Happy;
            cue.arms = if cue.height > 0 {
                Arms::Both
            } else {
                Arms::Down
            };
        }
        Act::Wave => {
            cue.eyes = Eyes::Happy;
            cue.arms = if odd(3) { Arms::Down } else { Arms::One };
            cue.height = i32::from(odd(6));
        }
        Act::Dance => {
            cue.eyes = munch(i / 5 % 4 < 3);
            cue.turn = if odd(5) { -1 } else { 1 };
            cue.height = [0, 2, 3, 2, 0][(i % 5) as usize];
            cue.arms = [Arms::One, Arms::Both, Arms::One, Arms::Down][(i / 5 % 4) as usize];
        }
        Act::Sing => {
            cue.eyes = munch(!odd(6));
            cue.turn = [0, 1, 1, 0, -1, -1][(i / 4 % 6) as usize];
            cue.crouch = i32::from(odd(4));
        }
        Act::Idea => {
            if i < 26 {
                cue.turn = 1;
                cue.eyes = if (12..14).contains(&i) {
                    Eyes::Shut
                } else {
                    Eyes::Open
                };
            } else {
                (cue.crouch, cue.height) = jump(i - 26);
                cue.eyes = if i < 30 { Eyes::Wide } else { Eyes::Happy };
                cue.arms = Arms::One;
            }
        }
        Act::Code => {
            if i < 54 {
                cue.crouch = i.min(2);
                cue.arms = if i > 4 && odd(2) {
                    Arms::One
                } else {
                    Arms::Down
                };
                cue.eyes = if i % 18 > 15 {
                    Eyes::Content
                } else {
                    Eyes::Open
                };
            } else {
                (cue.crouch, cue.height) = jump(i - 56);
                cue.eyes = Eyes::Happy;
                cue.arms = Arms::Both;
            }
        }
        Act::Gum => match i {
            0..8 => {
                cue.turn = 2;
                cue.eyes = Eyes::Content;
                cue.crouch = i32::from(odd(2));
            }
            8..32 => {
                cue.turn = 2;
                cue.eyes = if i < 20 { Eyes::Open } else { Eyes::Wide };
            }
            _ => cue.eyes = Eyes::Happy,
        },
        Act::Trip => match i {
            0..4 => {
                cue.turn = 2;
                cue.eyes = Eyes::Wide;
                cue.shift = i + 1;
                cue.height = [1, 2, 1, 0][i as usize];
            }
            4..28 => {
                cue.eyes = Eyes::Dizzy;
                cue.shift = 4;
                cue.crouch = 4;
            }
            _ => {
                cue.shift = (4 - (i - 28) / 2).max(0);
                cue.crouch = i32::from(i < 32);
                cue.turn = if i < 36 {
                    [1, -1][usize::from(odd(2))]
                } else {
                    0
                };
                cue.eyes = if i < 36 { Eyes::Shut } else { Eyes::Content };
            }
        },
        Act::Sleep => match i {
            0..12 => {
                cue.eyes = Eyes::Yawn;
                cue.arms = if i > 2 { Arms::Both } else { Arms::Down };
            }
            12..SLEPT => {
                cue.eyes = Eyes::Shut;
                cue.crouch = ((i - 12) / 2).min(3 + i32::from(odd(8)));
            }
            _ => {
                (cue.crouch, cue.height) = jump(i - SLEPT + 1);
                cue.eyes = if i < SLEPT + 9 {
                    Eyes::Wide
                } else {
                    Eyes::Content
                };
            }
        },
        Act::Love => {
            cue.eyes = if (3..31).contains(&i) {
                Eyes::Hearts
            } else {
                Eyes::Happy
            };
            cue.arms = if (3..12).contains(&i) {
                Arms::Both
            } else {
                Arms::Down
            };
            cue.height = i32::from(odd(4));
        }
        Act::Eat => {
            if i < CAUGHT {
                cue.turn = 2;
                cue.eyes = Eyes::Wide;
                cue.arms = if i > 6 { Arms::Both } else { Arms::Down };
            } else if i < EATEN {
                cue.turn = 2;
                cue.eyes = munch(odd(3));
                cue.crouch = i32::from(odd(3));
                cue.arms = Arms::One;
            } else {
                (cue.crouch, cue.height) = jump(i - EATEN - 2);
                cue.eyes = Eyes::Hearts;
                cue.arms = Arms::Both;
            }
        }
        Act::Crave => {
            let sighs = (24..34).contains(&i);
            cue.turn = i32::from((6..44).contains(&i));
            cue.eyes = if sighs { Eyes::Shut } else { Eyes::Open };
            cue.crouch = if sighs { 2 } else { 0 };
        }
        Act::Duet(duet, side) => return duet_cue(duet, side, i, cue),
    }
    cue
}

/// The `i`th frame of one side of a scene for two; `cue` is an agent at rest.
fn duet_cue(duet: Duet, side: Side, i: i32, mut cue: Cue) -> Cue {
    let left = side == Side::Left;
    let odd = |n: i32| i / n % 2 == 1;
    cue.turn = 2;
    match duet {
        Duet::HighFive => {
            cue.eyes = Eyes::Happy;
            if i < 19 {
                (cue.crouch, cue.height) = jump(i - 8);
                cue.shift = if cue.height > 0 { 2 } else { 0 };
                cue.arms = if cue.height > 0 {
                    Arms::Both
                } else {
                    Arms::Down
                };
            } else {
                cue.turn = 0;
                (cue.crouch, cue.height) = jump(i - 22);
                cue.arms = if i < 31 { Arms::Both } else { Arms::Down };
            }
        }
        Duet::Hug => {
            cue.shift = (i / 2).min((47 - i) / 2).min(3);
            cue.eyes = if (6..43).contains(&i) {
                Eyes::Content
            } else {
                Eyes::Open
            };
            cue.arms = if (4..44).contains(&i) {
                Arms::One
            } else {
                Arms::Down
            };
            cue.crouch = i32::from((8..40).contains(&i) && odd(5));
        }
        Duet::Chat => {
            let speaks = if left {
                (2..22).contains(&i)
            } else {
                (24..46).contains(&i)
            };
            if speaks {
                cue.eyes = if odd(3) { Eyes::Happy } else { Eyes::Open };
                cue.arms = if odd(6) { Arms::One } else { Arms::Down };
            } else if i >= 48 {
                cue.eyes = Eyes::Happy;
                cue.height = i32::from(i < 66 && odd(2));
            }
        }
        Duet::Ball => {
            let (flight, u) = (i / FLIGHT, i % FLIGHT);
            if flight < THROWS {
                let throws = (flight % 2 == 0) == left;
                cue.arms = if if throws { u < 4 } else { u > 9 } {
                    Arms::Both
                } else {
                    Arms::Down
                };
                cue.height = i32::from(throws && (1..4).contains(&u));
                cue.eyes = if throws && u < 8 {
                    Eyes::Happy
                } else {
                    Eyes::Open
                };
            } else {
                (cue.crouch, cue.height) = jump(i - FLIGHT * THROWS - 2);
                cue.eyes = Eyes::Happy;
                cue.arms = Arms::Both;
            }
        }
        Duet::Waltz => {
            cue.eyes = if i / 5 % 4 < 3 {
                Eyes::Happy
            } else {
                Eyes::Content
            };
            cue.turn = if odd(10) { 2 } else { 0 };
            cue.height = [0, 1, 2, 1, 0][(i % 5) as usize];
            cue.shift = i32::from(odd(10)) * 2;
            cue.arms = if odd(5) { Arms::Both } else { Arms::One };
        }
        Duet::Gift => {
            if left {
                cue.eyes = if i < 14 { Eyes::Content } else { Eyes::Happy };
                cue.arms = if i < 16 { Arms::Both } else { Arms::Down };
                cue.height = i32::from((OPENED..60).contains(&i) && odd(3));
            } else {
                cue.eyes = match i {
                    0..OPENED => Eyes::Wide,
                    OPENED..52 => Eyes::Hearts,
                    _ => Eyes::Happy,
                };
                (cue.crouch, cue.height) = jump(i - OPENED);
                cue.arms = if i >= OPENED { Arms::Both } else { Arms::Down };
            }
        }
        Duet::Boo => {
            if i >= 28 {
                cue.eyes = Eyes::Happy;
                cue.height = i32::from(i < 44 && odd(2));
            } else if left {
                cue.crouch = if i < 12 { 3 } else { 0 };
                cue.shift = (i / 3).min(4);
                cue.eyes = if i < 12 { Eyes::Content } else { Eyes::Happy };
                cue.arms = if i < 12 { Arms::Down } else { Arms::Both };
                cue.height = jump(i - 11).1;
            } else {
                cue.turn = if i < 13 { -1 } else { 2 };
                cue.eyes = if i < 13 { Eyes::Content } else { Eyes::Wide };
                (cue.crouch, cue.height) = jump(i - 12);
                cue.shift = if i < 14 { 0 } else { -2 };
            }
            if i >= 28 {
                let back = (44 - i).clamp(0, 8) / 2;
                cue.shift = if left { back } else { -back / 2 };
            }
        }
    }
    cue
}

/// When a sleeper wakes, a meal is caught and eaten up, and a present opens.
const SLEPT: i32 = 62;
const CAUGHT: i32 = 14;
const EATEN: i32 = 44;
const OPENED: i32 = 28;
/// How long a ball flies, and how many times it is thrown.
const FLIGHT: i32 = 14;
const THROWS: i32 = 4;

/// Where an agent is drawn, for the props around it.
pub struct Place {
    /// The middle of its head.
    pub x: i32,
    /// Where that would be had it not moved from its spot, for its name.
    pub spot: i32,
    /// The row its feet stand on when it is on the ground.
    pub ground: i32,
    /// The highest row of its head.
    pub top: i32,
    /// Its mouth.
    pub mouth: (i32, i32),
    /// 1 when it faces right, -1 when it faces left.
    pub ahead: i32,
    /// The colour of the air, which things that fade away turn into.
    pub air: Rgb,
}

/// Draws what an act shows besides the agent, in its `i`th frame. A closer friend, of a higher
/// `level`, sends more hearts. Of a scene for two, the left side draws everything.
pub fn draw_props(canvas: &mut Canvas, act: Act, i: i32, at: &Place, level: u8) {
    // Beside the head, below the names.
    let (side, brow) = (at.x + 10, at.ground - 13);
    match act {
        Act::Love => {
            for (k, start) in [4, 9, 15]
                .into_iter()
                .enumerate()
                .take(1 + usize::from(level) / 2)
            {
                float_heart(canvas, i - start, at.x + [9, -13, 12][k], at.ground - 9);
            }
        }
        Act::Dance => {
            let [x, y] =
                [[side, 9], [-11 + at.x, 5], [side + 2, 13], [at.x - 13, 11]][(i / 5 % 4) as usize];
            twinkle(canvas, x, at.ground - y, i % 5, CREAM);
        }
        Act::Sing => {
            for (k, colour) in [GREEN, PINK, BLUE].into_iter().enumerate() {
                let age = i - 2 - 10 * k as i32;
                let x = side + k as i32 % 2 * 3;
                float_note(canvas, age, x, at.ground - 7, [colour, at.air]);
            }
        }
        Act::Idea if i < 26 => {
            for k in 0..(i / 6).min(3) {
                canvas.stamp(&["##", "##"], side + 3 * k, brow + 5 - k, PAPER);
            }
        }
        Act::Idea => {
            let bulb = [".###.", "#####", "#####", ".###."];
            canvas.stamp(
                &bulb,
                side + 1,
                brow,
                if i / 2 % 2 == 0 { AMBER } else { CREAM },
            );
            canvas.stamp(&["#"], side + 2, brow + 1, WHITE);
            canvas.stamp(&[".#.", ".#."], side + 2, brow + 4, STONE);
            if i / 3 % 2 == 0 {
                canvas.stamp(
                    &["#.....#", ".......", ".......", "#.....#"],
                    side,
                    brow - 1,
                    AMBER,
                );
            }
        }
        Act::Code => draw_code(canvas, i, at),
        Act::Gum => {
            let (x, y) = (at.mouth.0 + at.ahead, at.mouth.1);
            match i {
                8..28 => {
                    let radius = 1 + (i - 8) / 5;
                    disc(canvas, x + at.ahead * radius, y, radius, PINK);
                    canvas.dot(x + at.ahead * radius - radius / 2, y - radius / 2, WHITE);
                }
                28..32 => burst(canvas, x + at.ahead * 4, y, i - 26, PINK),
                _ => {}
            }
        }
        Act::Trip if (5..28).contains(&i) => {
            for k in 0..3 {
                let angle = f64::from(i) / 12.0 * TAU + f64::from(k) * TAU / 3.0;
                let (x, y) = (
                    at.x + round(8.0 * angle.cos()),
                    at.top - 1 + round(1.6 * angle.sin()),
                );
                canvas.dot(x, y, AMBER);
                canvas.dot(x - 1, y, AMBER);
                canvas.dot(x, y - 1, CREAM);
            }
        }
        Act::Sleep => draw_sleep(canvas, i, at),
        Act::Eat => {
            let (x, y) = (at.mouth.0 + at.ahead * 7, at.mouth.1);
            if i < CAUGHT {
                badge(canvas, x, y - (CAUGHT - i) * 2, None);
            } else if i < EATEN {
                let bites = 3 * ((i - CAUGHT) / 8);
                badge(canvas, x - at.ahead * bites / 3, y, Some((bites, at.ahead)));
                if i / 3 % 2 == 1 {
                    let fall = i % 3;
                    canvas.dot(x - at.ahead * 5, y + 2 + fall, MERGED);
                    canvas.dot(x - at.ahead * 4 + 1, y + 1 + fall, mix(MERGED, WHITE, 0.4));
                }
            } else {
                float_heart(canvas, i - EATEN - 2, side, at.ground - 10);
            }
        }
        Act::Crave if (8..44).contains(&i) => {
            canvas.stamp(&["##", "##"], side, brow + 11, PAPER);
            if i >= 11 {
                bubble(canvas, side + 2, brow - 2, 13, 11);
                let fades = (24..34).contains(&i);
                badge(canvas, side + 8, brow + 3, None);
                if fades {
                    for (dx, dy) in (0..81).map(|n| (n % 9 - 4, n / 9 - 4)) {
                        canvas.tint(side + 8 + dx, brow + 3 + dy, PAPER, 0.55);
                    }
                }
            }
        }
        Act::Duet(duet, Side::Left) => draw_duet(canvas, duet, i, at),
        _ => {}
    }
}

/// The laptop, the code flying off it, and the green check at the end.
fn draw_code(canvas: &mut Canvas, i: i32, at: &Place) {
    const SIGNS: [&[&str]; 5] = [
        &["..#", ".#.", "#..", ".#.", "..#"],
        &["#.#", "###", "#.#", "###", "#.#"],
        &["#..", ".#.", "..#", ".#.", "#.."],
        &[".##", ".#.", "#..", ".#.", ".##"],
        &["..#", "..#", ".#.", "#..", "#.."],
    ];
    if (3..58).contains(&i) {
        canvas.stamp(
            &["########", "########", "########", "########"],
            at.x - 4,
            at.ground - 5,
            STONE,
        );
        canvas.stamp(
            &["########"],
            at.x - 4,
            at.ground - 5,
            mix(STONE, WHITE, 0.35),
        );
        canvas.stamp(
            &["##", "##"],
            at.x - 1,
            at.ground - 4,
            if i / 4 % 2 == 0 { GREEN } else { ICE },
        );
        canvas.stamp(
            &["##########"],
            at.x - 5,
            at.ground - 1,
            mix(STONE, WHITE, 0.55),
        );
    }
    for (k, sign) in SIGNS.into_iter().enumerate() {
        let age = i - 6 - 9 * k as i32;
        if (0..14).contains(&age) {
            let x = if k % 2 == 0 {
                at.x + 10 + age / 5
            } else {
                at.x - 13 - age / 5
            };
            let fresh = [GREEN, BLUE, AMBER, PINK, ICE][k];
            let colour = mix(fresh, at.air, f64::from((age - 8).max(0)) * 0.12);
            canvas.stamp(sign, x, at.ground - 7 - age / 2, colour);
        }
    }
    if i >= 54 {
        let check = [
            "......#", ".....##", "#...##.", "##.##..", ".###...", "..#....",
        ];
        canvas.stamp(&check, at.x + 10, at.ground - 10 - (i - 54).min(3), GREEN);
    }
}

/// The letters of sleep, the bubble at the nose, and the start when it pops.
fn draw_sleep(canvas: &mut Canvas, i: i32, at: &Place) {
    let (x, y) = (at.x + 10, at.ground);
    if (20..SLEPT).contains(&i) {
        for late in [0, 9] {
            let age = (i - 20 + late) % 18;
            let rise = age / 3;
            let (rows, up): (&[&str], i32) = if age < 7 {
                (&["##", ".#", "##"], 9)
            } else {
                (&["###", "..#", ".#.", "#..", "###"], 11)
            };
            if age < 15 && i - 20 >= age {
                canvas.stamp(rows, x + rise / 2, y - up - rise, BLUE);
            }
        }
        // It swells as the sleeper breathes out.
        let radius = [1, 1, 2, 3, 3, 2, 1, 1][(i / 2 % 8) as usize];
        disc(canvas, at.mouth.0 + 3 + radius, at.mouth.1, radius, ICE);
        canvas.dot(at.mouth.0 + 3 + radius / 2, at.mouth.1 - radius / 2, WHITE);
    } else if (SLEPT..SLEPT + 9).contains(&i) {
        burst(canvas, at.mouth.0 + 5, at.mouth.1, i - SLEPT + 1, ICE);
        canvas.stamp(&["##", "##", "##", "..", "##"], x, y - 15, AMBER);
    }
}

/// The props of a scene for two; `at` is where the left one stands.
fn draw_duet(canvas: &mut Canvas, duet: Duet, i: i32, at: &Place) {
    let middle = at.spot + duet.distance() / 2;
    let ground = at.ground;
    match duet {
        Duet::HighFive => {
            if (11..19).contains(&i) {
                burst(canvas, middle, ground - 13, i - 10, AMBER);
                twinkle(canvas, middle, ground - 13, (i - 11) / 2, WHITE);
            }
        }
        Duet::Hug => {
            if (10..44).contains(&i) {
                let y = ground - 12 - ((i - 10) / 6).min(3);
                heart(canvas, middle - 2, y, i >= 14 && i / 5 % 3 != 2);
            }
            for (k, start) in [18, 27].into_iter().enumerate() {
                float_heart(canvas, i - start, middle - 14 + 24 * k as i32, ground - 11);
            }
        }
        Duet::Chat => {
            let (rows, colour, from_left): (&[&str], Rgb, bool) = match i {
                4..22 => (&[".###.", "#...#", "...#.", ".....", "..#.."], BLUE, true),
                26..46 => (&["#...#", "#...#", ".#.#.", ".#.#.", "..#.."], INK, false),
                _ => {
                    float_heart(canvas, i - 50, middle - 2, ground - 7);
                    return;
                }
            };
            let y = ground - 15 - i32::from(i % 22 > 6);
            bubble(canvas, middle - 6, y, 13, 9);
            let tail = if from_left { middle - 5 } else { middle + 4 };
            canvas.stamp(
                &["##", if from_left { "#." } else { ".#" }],
                tail,
                y + 9,
                PAPER,
            );
            if from_left {
                canvas.stamp(rows, middle - 2, y + 2, colour);
            } else {
                // Three dots while it thinks, then the answer: a check.
                if i < 34 {
                    canvas.stamp(&["#..#..#"], middle - 3, y + 4, colour);
                } else {
                    let check = ["......#", ".....#.", "#...#..", ".#.#...", "..#...."];
                    canvas.stamp(&check, middle - 3, y + 2, rgb(0x2da44e));
                }
            }
        }
        Duet::Ball => {
            let (flight, u) = (i / FLIGHT, i % FLIGHT);
            let half = duet.distance() / 2 - 11;
            let (x, up) = if flight < THROWS {
                let along = f64::from(u) / f64::from(FLIGHT - 1);
                let way = if flight % 2 == 0 { along } else { 1.0 - along };
                let x = middle - half + round(way * f64::from(half * 2));
                (x, 7 + round(28.0 * along * (1.0 - along)))
            } else {
                // Dropped at last, it bounces out.
                let u = i - FLIGHT * THROWS;
                (
                    middle - half + u / 2,
                    [7, 5, 3, 2, 4, 5, 5, 4, 2, 3, 4, 3, 2, 2, 2, 2][u as usize],
                )
            };
            disc(canvas, x, ground - up, 2, RED);
            canvas.dot(x - 1, ground - up - 1, WHITE);
            let seam = [(0, -1), (1, 0), (0, 1), (-1, 0)][(i / 2 % 4) as usize];
            canvas.dot(x + seam.0, ground - up + seam.1, CREAM);
        }
        Duet::Waltz => {
            for (k, colour) in [PINK, GREEN, AMBER, BLUE].into_iter().enumerate() {
                let x = middle + [-2, -20, 1, 17][k];
                float_note(
                    canvas,
                    i - 2 - 10 * k as i32,
                    x,
                    ground - 9,
                    [colour, at.air],
                );
            }
        }
        Duet::Gift => {
            // It goes from one to the other, shakes, and springs open.
            let x = middle - 8 + ((i - 14) / 2).clamp(0, 5) * 2;
            let shakes = if (22..OPENED).contains(&i) { i % 2 } else { 0 };
            let (x, y) = (x + shakes, ground - 7);
            if i < 56 {
                canvas.stamp(&["#######", "#######", "#######", "#######"], x, y + 3, RED);
                canvas.stamp(&["#", "#", "#", "#"], x + 3, y + 3, CREAM);
                let lid = (i - OPENED).clamp(0, 12);
                if lid < 12 {
                    let (dx, up) = (lid / 2, [0, 3, 5, 7, 8, 8, 8, 7, 6, 4, 2, 0][lid as usize]);
                    canvas.stamp(
                        &["#########"],
                        x - 1 + dx,
                        y + 2 - up,
                        mix(RED, WHITE, 0.25),
                    );
                    canvas.stamp(&[".#.#.", "..#.."], x + 1 + dx, y - up, CREAM);
                }
            }
            let age = f64::from(i - OPENED);
            if (0.0..18.0).contains(&age) {
                for k in 0..14 {
                    let colour = [AMBER, GREEN, PINK, BLUE, CREAM][k % 5];
                    let (sideways, up) = ((k as f64 - 6.5) * 0.17, 1.5 + (k * 5 % 7) as f64 * 0.12);
                    let fall = up * age - 0.085 * age * age;
                    let y = y - round(fall).max(-6);
                    canvas.dot(x + 3 + round(sideways * age), y, colour);
                }
            }
        }
        Duet::Boo => {
            let (scared, y) = (at.spot + duet.distance() + 9, ground - 13);
            if (13..26).contains(&i) {
                canvas.stamp(&["##", "##", "##", "..", "##"], scared, y, AMBER);
            }
            if i < 12 {
                float_note(canvas, i, scared, ground - 8, [GREEN, at.air]);
            }
        }
    }
}

/// A heart five pixels wide, or three while it is small, from (x, y).
fn heart(canvas: &mut Canvas, x: i32, y: i32, big: bool) {
    if big {
        canvas.stamp(&[".#.#.", "#####", "#####", ".###.", "..#.."], x, y, RED);
        canvas.dot(x + 1, y + 1, [255, 200, 214]);
    } else {
        canvas.stamp(&["#.#", "###", ".#."], x + 1, y + 1, RED);
    }
}

/// A heart that rises, swaying, from (x, y) for eighteen frames.
fn float_heart(canvas: &mut Canvas, age: i32, x: i32, y: i32) {
    if (0..18).contains(&age) {
        let sway = [0, 1, 1, 0, -1, -1][(age / 3) as usize];
        heart(canvas, x + sway, y - age / 2, (3..15).contains(&age));
    }
}

/// A note that rises, swaying, from (x, y) for sixteen frames, and fades from one colour to the
/// other.
fn float_note(canvas: &mut Canvas, age: i32, x: i32, y: i32, [colour, air]: [Rgb; 2]) {
    if (0..16).contains(&age) {
        let note = ["..##", "..#.", "..#.", "###.", "##.."];
        let colour = mix(colour, air, f64::from((age - 11).max(0)) * 0.15);
        canvas.stamp(&note, x + age / 4 % 2, y - age / 2, colour);
    }
}

/// A star that opens and closes round (x, y) in five frames.
pub fn twinkle(canvas: &mut Canvas, x: i32, y: i32, age: i32, colour: Rgb) {
    let reach = [0, 1, 2, 1, 0].get(age as usize).copied().unwrap_or(0);
    for d in -reach..=reach {
        canvas.dot(x + d, y, colour);
        canvas.dot(x, y + d, colour);
    }
}

/// Eight sparks `reach` pixels from (x, y).
fn burst(canvas: &mut Canvas, x: i32, y: i32, reach: i32, colour: Rgb) {
    for k in 0..8 {
        let angle = f64::from(k) * TAU / 8.0;
        let reach = f64::from(reach + 1);
        canvas.dot(
            x + round(reach * angle.cos()),
            y + round(reach * angle.sin()),
            colour,
        );
    }
}

/// A filled circle.
fn disc(canvas: &mut Canvas, x: i32, y: i32, radius: i32, colour: Rgb) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy <= radius * radius + radius / 2 {
                canvas.dot(x + dx, y + dy, colour);
            }
        }
    }
}

/// A bubble to speak or dream in, from (x, y).
fn bubble(canvas: &mut Canvas, x: i32, y: i32, width: i32, height: i32) {
    for dy in 0..height {
        let inset = i32::from(dy == 0 || dy == height - 1);
        for dx in inset..width - inset {
            canvas.dot(x + dx, y + dy, PAPER);
        }
    }
}

/// The round purple badge of a merged pull request, centred on (x, y). `eaten` takes columns off
/// the side of an agent that faces 1, right, or -1, left.
fn badge(canvas: &mut Canvas, x: i32, y: i32, eaten: Option<(i32, i32)>) {
    let mark = [
        "##...", "##...", "#.#..", "#..##", "#..##", "##...", "##...",
    ];
    for dy in -4..=4_i32 {
        for dx in -4..=4_i32 {
            if dx * dx + dy * dy > 18 {
                continue;
            }
            // The bitten edge is ragged.
            let gone = |(bites, ahead): (i32, i32)| dx * ahead + 4 < bites + dy.rem_euclid(2);
            if eaten.is_some_and(|eaten| eaten.0 > 0 && gone(eaten)) {
                continue;
            }
            let row = mark
                .get((dy + 3) as usize)
                .map_or(&b""[..], |row| row.as_bytes());
            let marked = row.get((dx + 2) as usize) == Some(&b'#');
            canvas.dot(x + dx, y + dy, if marked { WHITE } else { MERGED });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenes::NIGHT;

    /// Every act, each scene for two from both sides.
    fn acts() -> Vec<Act> {
        let alone = [
            Act::Rest,
            Act::Look,
            Act::Hop,
            Act::Wave,
            Act::Dance,
            Act::Sing,
            Act::Idea,
            Act::Code,
            Act::Gum,
            Act::Trip,
            Act::Sleep,
            Act::Love,
            Act::Eat,
            Act::Crave,
        ];
        let both = |duet| [Side::Left, Side::Right].map(|side| Act::Duet(duet, side));
        alone
            .into_iter()
            .chain(DUETS.into_iter().flat_map(both))
            .collect()
    }

    #[test]
    fn every_act_ends_on_the_ground_where_it_started() {
        for act in acts() {
            let last = cue(act, act.frames() - 1);
            assert_eq!((last.height, last.shift), (0, 0), "{act:?}");
            for i in 0..act.frames() {
                let cue = cue(act, i);
                assert!((0..=5).contains(&cue.height), "{act:?} at {i}");
                assert!((0..=4).contains(&cue.crouch), "{act:?} at {i}");
            }
        }
    }

    #[test]
    fn every_act_is_drawn_from_start_to_end() {
        let place = Place {
            x: 40,
            spot: 40,
            ground: 31,
            top: 15,
            mouth: (42, 24),
            ahead: 1,
            air: NIGHT,
        };
        for act in acts() {
            let mut canvas = Canvas::new(120, 36, NIGHT);
            for i in 0..act.frames() {
                draw_props(&mut canvas, act, i, &place, 5);
            }
            let quiet = matches!(act, Act::Rest | Act::Look | Act::Hop | Act::Wave)
                || matches!(act, Act::Duet(_, Side::Right));
            let drew = canvas.dots.iter().any(|&dot| dot != Some(NIGHT));
            assert_eq!(drew, !quiet, "{act:?}");
        }
    }
}
