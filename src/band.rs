//! The band: a low strip for a README where the coding agents stroll, meet and get up to
//! things. It is drawn on a coarse grid, 280 wide, scaled three times, as a seamless loop.
//!
//! The same agents, as close and as fed, in the same scene, as high and with the same edge
//! always give the same bytes. A profile
//! repository that turns the scene every day therefore stores five files, not one more every day.

use crate::acts::{self, Cue, Place};
use crate::agents::{BEST_FRIENDS, Pet};
use crate::canvas::{Canvas, Rgb, index_box, noise};
use crate::edge::{self, Edge};
use crate::label::{self, Icons, Label};
use crate::plan::{Moment, plan};
use crate::scenes::{AMBER, CREAM, FRAMES, Height, NIGHT, PIXEL, Scene, W};
use crate::sprites::{self, Arms, Eyes, Pose};

/// Width of the GIF in pixels.
pub const WIDTH: usize = (W * PIXEL) as usize;
/// How long a frame lasts, in centiseconds.
const DELAY: u16 = 8;
/// The most agents a band holds: more would hide each other.
pub const MAX_PETS: usize = 8;

/// Pets walking in a scene.
pub struct Band {
    scene: Scene,
    height: Height,
    edge: Edge,
    /// Which pixels the edge leaves in every frame.
    mask: Vec<bool>,
    pets: Vec<Pet>,
    /// Each pet's loop, one moment a frame.
    walks: Vec<Vec<Moment>>,
    /// The highest row of each pet standing still, where its name goes.
    tops: Vec<i32>,
    icons: Icons,
}

impl Band {
    /// Sends the first `MAX_PETS` pets for a walk.
    pub fn new(mut pets: Vec<Pet>, scene: Scene, height: Height, edge: Edge) -> Band {
        pets.truncate(MAX_PETS);
        let still = Pose {
            turn: 0,
            step: 0,
            crouch: 0,
            eyes: Eyes::Open,
            arms: Arms::Down,
            tick: 0,
        };
        let top = |pet: &Pet| sprites::draw(pet.agent.look, &still).top;
        Band {
            walks: plan(&pets, 3 + scene as i64, edge.room().0),
            tops: pets.iter().map(top).collect(),
            icons: Icons::load(),
            mask: edge.mask(height.rows()),
            height,
            edge,
            scene,
            pets,
        }
    }

    /// Draws one frame, row by row; `None` is transparent.
    fn frame(&self, f: usize) -> Vec<Option<Rgb>> {
        let mut canvas = Canvas::new(W, self.height.rows(), NIGHT);
        self.scene.draw(&mut canvas, self.height, f as i32);
        // Every other pet walks a step behind, and those are drawn first.
        let behind = (1..self.pets.len()).step_by(2);
        let order: Vec<usize> = behind.chain((0..self.pets.len()).step_by(2)).collect();
        let places: Vec<Place> = order
            .iter()
            .map(|&i| self.draw_pet(&mut canvas, i, f))
            .collect();
        let mut props = Canvas::clear(W, self.height.rows());
        for (&i, place) in order.iter().zip(&places) {
            if let Some((act, since)) = self.walks[i][f].act {
                acts::draw_props(&mut props, act, since, place, self.pets[i].level);
            }
        }
        canvas.lay(&props, if self.scene.is_day() { 0.5 } else { 0.0 });
        let mut picture = canvas.scaled(PIXEL);
        let (side, highest) = self.edge.room();
        let labels = order.iter().zip(&places).rev().map(|(&i, place)| {
            let top = place.ground + self.tops[i] - 2;
            let y = (top * PIXEL - label::HEIGHT).max(highest * PIXEL + 1);
            Label::over(&self.pets[i], place.spot * PIXEL, y)
        });
        for label in label::spread(labels.collect(), WIDTH as i32, side * PIXEL + 8) {
            label.draw(&mut picture, &self.icons);
        }
        // Frames are laid over each other, so what the page shows through must never change.
        edge::cut(&mut picture, &self.mask);
        picture.dots
    }

    /// Draws a pet as it is in a frame, and returns where that is.
    fn draw_pet(&self, canvas: &mut Canvas, i: usize, f: usize) -> Place {
        let (pet, moment) = (&self.pets[i], self.walks[i][f]);
        let walking = Cue {
            eyes: Eyes::Open,
            arms: Arms::Down,
            turn: 2,
            crouch: 0,
            height: 0,
            shift: 0,
        };
        let cue = moment
            .act
            .map_or(walking, |(act, since)| acts::cue(act, since));
        let blinks = cue.eyes == Eyes::Open && (f + pet.agent.id.len() * 7) % 40 < 2;
        let sprite = sprites::draw(
            pet.agent.look,
            &Pose {
                turn: cue.turn,
                step: if moment.act.is_none() { f / 2 % 4 } else { 0 },
                crouch: cue.crouch,
                eyes: if blinks { Eyes::Shut } else { cue.eyes },
                arms: cue.arms,
                tick: f % 8,
            },
        );
        let ahead = if moment.right { 1 } else { -1 };
        let x = moment.x + cue.shift * ahead;
        let ground = self.height.ground() + i32::from(i % 2 == 0);
        let y = ground - cue.height;
        let across = |dx: i32| x + if moment.right { dx } else { 15 - dx };
        for (dx, dy, colour) in sprite.dots {
            canvas.dot(across(dx), y + dy, colour);
        }
        if pet.level == BEST_FRIENDS && moment.act.is_none() {
            // A best friend leaves sparkles behind.
            for late in [0, 7, 13] {
                let (age, turn) = ((f + late) % 18, ((f + late) % FRAMES / 18) as i64);
                let up = 3 + (noise(turn, late as u32) * 11.0) as i32;
                let trail = x + 8 - ahead * (11 + age as i32 / 2);
                if age < 5 {
                    let colour = if late == 7 { CREAM } else { AMBER };
                    acts::twinkle(canvas, trail, ground - up, age as i32, colour);
                }
            }
        }
        Place {
            x: x + 8,
            spot: moment.x + 8,
            ground: y,
            top: y + sprite.top,
            mouth: (across(sprite.mouth.0), y + sprite.mouth.1),
            ahead,
            air: self.scene.air(),
        }
    }
}

/// Encodes the band as a GIF that repeats forever. The first frame is whole; each later one holds
/// only the box round the pixels that changed, and leaves the rest of the picture standing.
pub fn encode(band: &Band) -> Result<Vec<u8>, gif::EncodingError> {
    let height = (band.height.rows() * PIXEL) as usize;
    let mut encoder = gif::Encoder::new(Vec::new(), WIDTH as u16, height as u16, &[])?;
    encoder.set_repeat(gif::Repeat::Infinite)?;
    let mut before = vec![None; WIDTH * height];
    for f in 0..FRAMES {
        let now = band.frame(f);
        let changed: Vec<Option<Rgb>> = now
            .iter()
            .zip(&before)
            .map(|(now, before)| now.filter(|_| now != before))
            .collect();
        encoder.write_frame(&gif::Frame {
            delay: DELAY,
            dispose: gif::DisposalMethod::Keep,
            ..index_box(&changed, WIDTH)
        })?;
        before = now;
    }
    encoder.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{AGENTS, Stats, choose};
    use crate::edge::EDGES;
    use crate::scenes::HEIGHTS;

    /// The first `count` agents, the first of them a fed best friend.
    fn pets(count: usize) -> Vec<Pet> {
        let ids: Vec<&str> = AGENTS.iter().map(|agent| agent.id).take(count).collect();
        let mut pets = choose(&ids.join(","), &Stats::default()).unwrap();
        (pets[0].level, pets[0].fed) = (BEST_FRIENDS, true);
        pets
    }

    #[test]
    fn the_gif_has_every_frame_and_repeats_forever() {
        let gif = encode(&Band::new(
            pets(3),
            Scene::Meadow,
            Height::Medium,
            Edge::Clean,
        ))
        .unwrap();
        let mut decoder = gif::DecodeOptions::new().read_info(&gif[..]).unwrap();
        assert_eq!((decoder.width(), decoder.height()), (WIDTH as u16, 144));
        let mut frames = 0;
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            assert_eq!(frame.delay, DELAY);
            frames += 1;
        }
        assert_eq!(frames, FRAMES);
        assert_eq!(decoder.repeat(), gif::Repeat::Infinite);
    }

    #[test]
    fn the_same_pets_in_the_same_scene_give_the_same_picture() {
        let [once, again, elsewhere] = [Scene::Crypt, Scene::Crypt, Scene::Beach]
            .map(|scene| encode(&Band::new(pets(2), scene, Height::Medium, Edge::Clean)).unwrap());
        assert_eq!(once, again);
        assert_ne!(once, elsewhere);
    }

    #[test]
    fn the_page_shows_through_the_edge_and_nowhere_else() {
        for ((name, edge), (_, height)) in EDGES.into_iter().zip(HEIGHTS.into_iter().cycle()) {
            let band = Band::new(pets(8), Scene::Beach, height, edge);
            let mask = edge.mask(height.rows());
            for f in (0..FRAMES).step_by(60) {
                let stays = band
                    .frame(f)
                    .iter()
                    .map(Option::is_some)
                    .collect::<Vec<_>>();
                assert!(stays == mask, "{name}, frame {f}");
            }
        }
    }

    #[test]
    fn a_crowd_is_cut_to_what_fits() {
        assert_eq!(
            Band::new(
                pets(AGENTS.len()),
                Scene::Beach,
                Height::Medium,
                Edge::Clean
            )
            .pets
            .len(),
            MAX_PETS
        );
    }
}
