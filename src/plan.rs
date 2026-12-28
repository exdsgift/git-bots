//! Who goes where and when: every agent walks, stops for something, meets a neighbour, and ends
//! where it began, so that the loop has no seam.

use crate::acts::{Act, DUETS, Side};
use crate::agents::Pet;
use crate::canvas::{noise, round};
use crate::label;
use crate::scenes::{FRAMES, PIXEL, W};
use std::collections::HashSet;

const LOOP: i32 = FRAMES as i32;
/// Plans tried for a band; the liveliest one where the agents hide each other least is kept.
const TRIES: u32 = 700;
/// The shortest way worth going before stopping again.
const SHORTEST_STROLL: i32 = 14;
/// Heads closer than this hide each other.
const HEAD: i32 = 19;

/// Where an agent is in one frame and what it does there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Moment {
    /// The left edge of its head.
    pub x: i32,
    /// Whether it faces right.
    pub right: bool,
    /// What it stopped to do and since how many frames, or `None` while it walks.
    pub act: Option<(Act, i32)>,
}

/// Something an agent does at a set time and place.
#[derive(Clone, Copy)]
struct Stop {
    at: i32,
    x: i32,
    right: bool,
    act: Act,
}

impl Stop {
    /// Whether an agent can do both, with time to walk from either to the other.
    fn fits(&self, other: &Stop) -> bool {
        let walk = (self.x - other.x).abs() + 2;
        let gap = |a: &Stop, b: &Stop| (b.at - a.at).rem_euclid(LOOP) - a.act.frames();
        gap(self, other) >= walk && gap(other, self) >= walk
    }
}

/// Plans the loop of each pet, one moment a frame, leaving `margin` free at both sides. The same
/// pets, seed and margin give the same plan.
pub fn plan(pets: &[Pet], seed: i64, margin: i32) -> Vec<Vec<Moment>> {
    // The leftmost and rightmost places of a head, which leave room for what floats beside it.
    let ends = (f64::from(12 + margin), f64::from(W - 32 - margin));
    let lane = f64::from(W) / pets.len() as f64;
    let mut best: Option<(f64, Vec<Vec<Moment>>)> = None;
    for attempt in 0..TRIES {
        let mut drawn = seed * 100_003;
        let mut draw = || {
            drawn += 1;
            noise(drawn, attempt)
        };
        let (stops, met) = arrange(pets, lane, ends, &mut draw);
        let walks: Vec<Vec<Moment>> = pets
            .iter()
            .zip(stops)
            .enumerate()
            .map(|(i, (pet, stops))| {
                let home = (i as f64 + 0.5) * lane - 8.0;
                stroll(pet, stops, (home, reach(lane), ends), &mut draw)
            })
            .collect();
        let cost = crowding(pets, &walks) - 60.0 * f64::from(met);
        if best.as_ref().is_none_or(|(least, _)| cost < *least) {
            best = Some((cost, walks));
        }
    }
    best.map_or_else(Vec::new, |(_, walks)| walks)
}

/// How far from the middle of its lane an agent strolls: into the next lanes when there is room.
fn reach(lane: f64) -> f64 {
    (lane - 14.0).clamp(18.0, 58.0)
}

/// A place within reach of home and between the ends, from a number `draw`n from 0 up to 1.
fn spot((home, reach, ends): (f64, f64, (f64, f64)), draw: f64) -> i32 {
    round((home + (draw * 2.0 - 1.0) * reach).clamp(ends.0, ends.1))
}

/// Sets what must happen: neighbours meet, each time for another scene, and every agent with a
/// bond shows it. Returns each agent's stops, at least one, and how many scenes for two there are.
fn arrange(
    pets: &[Pet],
    lane: f64,
    ends: (f64, f64),
    draw: &mut impl FnMut() -> f64,
) -> (Vec<Vec<Stop>>, u32) {
    let mut stops: Vec<Vec<Stop>> = vec![Vec::new(); pets.len()];
    let mut met = 0;
    let wanted = if pets.len() < 2 {
        0
    } else {
        pets.len().div_ceil(2) + 1
    };
    for duet in shuffled(DUETS.map(|duet| (duet, 1.0)), draw)
        .into_iter()
        .take(wanted)
    {
        for _ in 0..12 {
            let i = (draw() * (pets.len() - 1) as f64) as usize;
            let at = (draw() * f64::from(LOOP)) as i32;
            let border = (i + 1) as f64 * lane - 8.0 - f64::from(duet.distance()) / 2.0;
            let last = ends.1 - f64::from(duet.distance());
            let x = round((border + (draw() - 0.5) * lane * 0.4).clamp(ends.0, last));
            let [left, right] =
                [(Side::Left, x), (Side::Right, x + duet.distance())].map(|(side, x)| Stop {
                    at,
                    x,
                    right: side == Side::Left,
                    act: Act::Duet(duet, side),
                });
            let free = |stop: &Stop, taken: &[Stop]| taken.iter().all(|other| stop.fits(other));
            if free(&left, &stops[i]) && free(&right, &stops[i + 1]) {
                stops[i].push(left);
                stops[i + 1].push(right);
                met += 1;
                break;
            }
        }
    }
    for (i, (pet, stops)) in pets.iter().zip(&mut stops).enumerate() {
        let mut acts = pet.rituals();
        if acts.is_empty() && stops.is_empty() {
            acts.push(Act::Wave);
        }
        for act in acts {
            for _ in 0..12 {
                let stop = Stop {
                    at: (draw() * f64::from(LOOP)) as i32,
                    x: spot(((i as f64 + 0.5) * lane - 8.0, reach(lane), ends), draw()),
                    right: draw() < 0.5,
                    act,
                };
                if stops.iter().all(|other| stop.fits(other)) {
                    stops.push(stop);
                    break;
                }
            }
        }
        stops.sort_by_key(|stop| stop.at);
    }
    (stops, met)
}

/// Items in a random order, those of a greater weight sooner; a weight of 0 leaves one out.
fn shuffled<T>(
    items: impl IntoIterator<Item = (T, f64)>,
    draw: &mut impl FnMut() -> f64,
) -> Vec<T> {
    let weighed = items.into_iter().filter(|(_, weight)| *weight > 0.0);
    let mut order: Vec<(f64, T)> = weighed
        .map(|(item, weight)| (draw().powf(1.0 / weight), item))
        .collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    order.into_iter().map(|(_, item)| item).collect()
}

/// Fills the time between an agent's stops with strolls to a `spot` in its range and things to do.
fn stroll(
    pet: &Pet,
    stops: Vec<Stop>,
    range: (f64, f64, (f64, f64)),
    draw: &mut impl FnMut() -> f64,
) -> Vec<Moment> {
    let first = stops[0];
    let mut walk: Vec<Moment> = Vec::with_capacity(FRAMES);
    let mut to_do = shuffled(pet.habits(), draw);
    for (stop, next) in stops.iter().zip(stops.iter().cycle().skip(1)) {
        perform(&mut walk, stop.x, stop.right, stop.act, stop.act.frames());
        let (mut x, mut right) = (stop.x, stop.right);
        // When the next stop starts, in frames since the first.
        let until = match (next.at - first.at).rem_euclid(LOOP) {
            0 => FRAMES,
            frames => frames as usize,
        };
        for _ in 0..8 {
            let left = (until - walk.len()) as i32;
            let to = spot(range, draw());
            let away = (to - x).abs();
            let time = left - away - (next.x - to).abs();
            let Some(i) = to_do.iter().position(|act| act.frames() <= time) else {
                continue;
            };
            if away >= SHORTEST_STROLL {
                let act = to_do.remove(i);
                right = go(&mut walk, x, to);
                x = to;
                perform(&mut walk, x, right, act, act.frames());
            }
        }
        let spare = (until - walk.len()) as i32 - (next.x - x).abs();
        perform(&mut walk, x, right, Act::Rest, spare);
        go(&mut walk, x, next.x);
    }
    walk.rotate_right(first.at as usize);
    walk
}

/// Stands at `x` doing something for some frames.
fn perform(walk: &mut Vec<Moment>, x: i32, right: bool, act: Act, frames: i32) {
    walk.extend((0..frames).map(|i| Moment {
        x,
        right,
        act: Some((act, i)),
    }));
}

/// Walks from `x` to `to`, a pixel a frame, and returns whether that is to the right.
fn go(walk: &mut Vec<Moment>, x: i32, to: i32) -> bool {
    let right = to >= x;
    let step = (to - x).signum();
    walk.extend((1..=(to - x).abs()).map(|i| Moment {
        x: x + step * i,
        right,
        act: None,
    }));
    right
}

/// How much the agents hide each other, stand idle, or all do the same thing.
fn crowding(pets: &[Pet], walks: &[Vec<Moment>]) -> f64 {
    let mut cost = 0.0;
    for f in (0..FRAMES).step_by(3) {
        for i in 0..walks.len() {
            for j in 0..i {
                let (a, b) = (walks[i][f], walks[j][f]);
                let distance = (a.x - b.x).abs();
                if distance < HEAD {
                    // Passing is fine, stopping in front of each other is not.
                    cost += if a.act.is_none() || b.act.is_none() {
                        3.0
                    } else {
                        14.0
                    };
                } else if distance * 2 * PIXEL
                    < label::width(pets[i].agent.name) + label::width(pets[j].agent.name)
                {
                    cost += 0.6;
                }
                let same = |a: Option<(Act, i32)>| a.map(|(act, _)| act);
                if a.act.is_some() && same(a.act) == same(b.act) {
                    cost += 1.5;
                }
            }
        }
    }
    for (pet, walk) in pets.iter().zip(walks) {
        let share = |wanted: &dyn Fn(&Moment) -> bool| {
            walk.iter().filter(|moment| wanted(moment)).count() as f64 / FRAMES as f64
        };
        let resting = share(&|moment| matches!(moment.act, Some((Act::Rest, _))));
        let walking = share(&|moment| moment.act.is_none());
        let acts: HashSet<Option<Act>> = walk.iter().map(|m| m.act.map(|(act, _)| act)).collect();
        cost += resting * 160.0 + (walking - 0.4).abs() * 80.0;
        cost -= 6.0 * acts.len() as f64;
        // What shows a bond may find no room beside the scenes for two; such a plan is no good.
        let missing = pet
            .rituals()
            .into_iter()
            .filter(|&act| !acts.contains(&Some(act)));
        cost += 500.0 * missing.count() as f64;
    }
    cost
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::{AGENTS, Stats, choose};

    fn pets(count: usize, level: u8, fed: bool) -> Vec<Pet> {
        let ids: Vec<&str> = AGENTS.iter().map(|agent| agent.id).take(count).collect();
        let mut pets = choose(&ids.join(","), &Stats::default()).unwrap();
        for pet in &mut pets {
            (pet.level, pet.fed) = (level, fed);
        }
        pets
    }

    #[test]
    fn every_walk_closes_without_a_leap() {
        for count in [1, 2, 5, 8] {
            for walk in plan(&pets(count, 0, false), 3, 0) {
                assert_eq!(walk.len(), FRAMES);
                for f in 0..FRAMES {
                    let (now, next) = (walk[f], walk[(f + 1) % FRAMES]);
                    assert!((now.x - next.x).abs() <= 1, "{count} agents leap at {f}");
                    assert!((0..W - 16).contains(&now.x));
                }
            }
        }
    }

    #[test]
    fn neighbours_meet_face_to_face_at_the_same_time() {
        let walks = plan(&pets(5, 2, true), 3, 0);
        let mut met = HashSet::new();
        for f in 0..FRAMES {
            for (i, walk) in walks.iter().enumerate() {
                let Some((Act::Duet(duet, Side::Left), since)) = walk[f].act else {
                    continue;
                };
                let partner = walks[i + 1][f];
                assert_eq!(partner.act, Some((Act::Duet(duet, Side::Right), since)));
                assert_eq!(partner.x - walk[f].x, duet.distance());
                assert!(walk[f].right && !partner.right);
                met.insert(duet);
            }
        }
        assert!(met.len() >= 3, "only {met:?}");
    }

    #[test]
    fn a_bond_shows_in_every_loop() {
        let does = |walk: &[Moment], act: Act| walk.iter().any(|m| m.act == Some((act, 0)));
        for (level, fed, shown, hidden) in [
            (5, true, Act::Eat, Act::Crave),
            (5, false, Act::Crave, Act::Eat),
        ] {
            for walk in plan(&pets(3, level, fed), 4, 0) {
                assert!(does(&walk, shown) && does(&walk, Act::Love) && !does(&walk, hidden));
            }
        }
        for walk in plan(&pets(3, 0, false), 4, 0) {
            assert!(!does(&walk, Act::Eat) && !does(&walk, Act::Crave) && !does(&walk, Act::Love));
        }
    }
}
