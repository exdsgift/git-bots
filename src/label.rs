//! The names over the agents' heads: the provider's icon, the name in pixel letters as over a
//! Minecraft player, and under them a bar that fills as you and the agent become friends.

use crate::agents::{AGENTS, BEST_FRIENDS, Pet};
use crate::canvas::{Canvas, Rgb, glyph, letters_width, rgb};
use crate::scenes::WHITE;

/// Side of a letter's pixel; the names are drawn finer than the agents.
const PIXEL: i32 = 2;
/// Side of an icon, and the room round it and the name.
const ICON: i32 = 16;
const MARGIN: i32 = 4;
/// Height of a label, and of the bar at its bottom.
pub const HEIGHT: i32 = 22;
const BAR: i32 = 2;
/// Names whose middles are closer than this do not fit beside each other.
const CROWDED: i32 = 56;
/// Room left between two names.
const GAP: i32 = 3;

/// The box behind a name, which lets some of the scene through.
const BOX: Rgb = [52, 50, 68];
const BOX_SHARE: f64 = 0.74;
const SHADOW: Rgb = [74, 70, 88];
/// The letters of a best friend's name.
const GOLD: Rgb = rgb(0xffd75f);
const GOLD_SHADOW: Rgb = rgb(0x6b5320);
/// The bar, filled and empty.
const AFFECTION: Rgb = rgb(0xff5f8a);
const NO_AFFECTION: Rgb = rgb(0x262433);

/// The icons of `AGENTS`, one under the other in that order, drawn for the colour of `BOX`.
static ICONS: &[u8] = include_bytes!("icons.gif");

/// The agents' icons, `None` where one is transparent.
pub struct Icons(Vec<Option<Rgb>>);

impl Icons {
    /// Unpacks the icons this program carries.
    pub fn load() -> Icons {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(ICONS).expect("the icons are a GIF");
        let frame = decoder.read_next_frame().ok().flatten();
        let frame = frame.expect("the icons have a frame");
        let colour = |&[r, g, b, a]: &[u8; 4]| (a > 0).then_some([r, g, b]);
        Icons(frame.buffer.as_chunks().0.iter().map(colour).collect())
    }

    /// The icon of an agent, row by row.
    fn of(&self, id: &str) -> &[Option<Rgb>] {
        let side = (ICON * ICON) as usize;
        let place = AGENTS.iter().position(|agent| agent.id == id);
        place.map_or(&[], |i| &self.0[i * side..(i + 1) * side])
    }
}

/// The width of a label in the GIF's pixels.
pub fn width(name: &str) -> i32 {
    MARGIN + ICON + MARGIN + letters_width(name) * PIXEL + MARGIN
}

/// A name placed in the picture.
pub struct Label<'a> {
    pet: &'a Pet,
    x: i32,
    y: i32,
}

impl<'a> Label<'a> {
    /// A label centred over `middle`, with its top at `y`.
    pub fn over(pet: &'a Pet, middle: i32, y: i32) -> Label<'a> {
        let x = middle - width(pet.agent.name) / 2;
        Label { pet, x, y }
    }

    fn end(&self) -> i32 {
        self.x + width(self.pet.agent.name)
    }

    fn middle(&self) -> i32 {
        (self.x + self.end()) / 2
    }

    /// Draws the label: box, icon, name and bar.
    pub fn draw(&self, picture: &mut Canvas, icons: &Icons) {
        let Pet { agent, level, .. } = *self.pet;
        for y in self.y..self.y + HEIGHT {
            for x in self.x..self.end() {
                picture.tint(x, y, BOX, BOX_SHARE);
            }
        }
        for (i, dot) in (0..).zip(icons.of(agent.id)) {
            if let Some(colour) = *dot {
                let (x, y) = (self.x + MARGIN + i % ICON, self.y + 2 + i / ICON);
                picture.dot(x, y, colour);
            }
        }
        let (ink, shadow) = if level == BEST_FRIENDS {
            (GOLD, GOLD_SHADOW)
        } else {
            (WHITE, SHADOW)
        };
        let left = self.x + MARGIN + ICON + MARGIN;
        for (offset, colour) in [(PIXEL, shadow), (0, ink)] {
            write(
                picture,
                agent.name,
                left + offset,
                self.y + 1 + offset,
                colour,
            );
        }
        if level > 0 {
            let filled = width(agent.name) * i32::from(level) / i32::from(BEST_FRIENDS);
            for y in self.y + HEIGHT - BAR..self.y + HEIGHT {
                for x in self.x..self.end() {
                    let full = x < self.x + filled;
                    picture.dot(x, y, if full { AFFECTION } else { NO_AFFECTION });
                }
            }
        }
    }
}

/// Writes a name in pixel letters from (x, y).
fn write(picture: &mut Canvas, name: &str, mut x: i32, y: i32, colour: Rgb) {
    for letter in name.chars() {
        let (width, rows) = glyph(letter);
        for (j, row) in (0..).zip(rows) {
            for i in (0..width).filter(|i| row >> (width - 1 - i) & 1 != 0) {
                for k in 0..PIXEL * PIXEL {
                    let (dx, dy) = (k % PIXEL, k / PIXEL);
                    picture.dot(x + i * PIXEL + dx, y + j * PIXEL + dy, colour);
                }
            }
        }
        x += (width + 1) * PIXEL;
    }
}

/// Lets every name be read: of two agents that pass each other the one in front, first in
/// `labels`, keeps its name, and names that would touch make room for each other.
pub fn spread(labels: Vec<Label>, picture_width: i32, margin: i32) -> Vec<Label> {
    let mut shown: Vec<Label> = Vec::new();
    for label in labels {
        if shown
            .iter()
            .all(|other| (label.middle() - other.middle()).abs() >= CROWDED)
        {
            shown.push(label);
        }
    }
    shown.sort_by_key(Label::middle);
    let (first, last) = (margin, picture_width - margin);
    // Each round passes the push on to the next neighbour.
    for _ in 0..shown.len() {
        for i in 1..shown.len() {
            let over = shown[i - 1].end() + GAP - shown[i].x;
            if over > 0 {
                shown[i - 1].x -= over / 2;
                shown[i].x += over - over / 2;
            }
        }
        for label in &mut shown {
            label.x = label.x.clamp(first, last - width(label.pet.agent.name));
        }
    }
    shown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{Stats, choose};

    #[test]
    fn every_agent_has_an_icon_and_every_letter_of_its_name() {
        let icons = Icons::load();
        assert_eq!(icons.0.len(), AGENTS.len() * (ICON * ICON) as usize);
        for agent in &AGENTS {
            let drawn = icons.of(agent.id).iter().flatten().count();
            assert!(drawn > 40, "the icon of {} is nearly empty", agent.id);
            for letter in agent.name.chars().filter(|letter| *letter != ' ') {
                assert!(
                    glyph(letter).1.iter().any(|&row| row > 0),
                    "no letter {letter:?}"
                );
            }
        }
    }

    #[test]
    fn names_make_room_for_each_other() {
        let pets = choose("claude, codex, copilot", &Stats::default()).unwrap();
        let labels = |middles: [i32; 3]| {
            let labels = pets
                .iter()
                .zip(middles)
                .map(|(pet, middle)| Label::over(pet, middle, 0));
            spread(labels.collect(), 840, 8)
        };
        let close = labels([400, 470, 540]);
        assert_eq!(close.len(), 3);
        assert!(close.windows(2).all(|pair| pair[0].end() < pair[1].x));
        // Of two that pass each other only the first of the list, the one in front, keeps its name.
        let passing = labels([400, 410, 700]);
        let ids: Vec<&str> = passing.iter().map(|label| label.pet.agent.id).collect();
        assert_eq!(ids, ["claude", "copilot"]);
        assert!(
            labels([0, 400, 839])
                .iter()
                .all(|label| label.x > 0 && label.end() < 840)
        );
    }
}
