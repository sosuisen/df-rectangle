use std::f64::consts::TAU;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::random::Random;

const CENTER: f64 = 50.;
const HALF_SIDE: f64 = 48.;
const QUARTER: f64 = TAU / 4.;
const LONGEST_STEP: f64 = TAU / 48.;
const DEEPEST_DENT: f64 = 0.2;
const TIE_MARGIN: f64 = 1e-6;
const SAMPLES_PER_HALF_SIDE: usize = 90;
const SAMPLES: usize = SAMPLES_PER_HALF_SIDE * 8;

pub struct Outline {
    rounding: f64,
    wobble: f64,
    noise: Noise,
}

pub struct Ruler(Vec<f64>);

struct Place {
    side: i32,
    along: f64,
}

impl Outline {
    pub fn new(rounding: f64, wobble: f64, random: &mut Random) -> Self {
        Self {
            rounding,
            wobble,
            noise: Noise::new([2., 3., 4., 5., 6.], random),
        }
    }

    pub fn path(&self, depth: f64) -> String {
        let mut path = String::new();
        step_to(&mut path, 'M', self.position(0., depth));
        trace(
            &mut path,
            |angle| self.position(angle, depth),
            &self.stops(0., TAU),
        );
        path.push('Z');
        path
    }

    pub fn position(&self, angle: f64, depth: f64) -> Point {
        let dent = self.wobble * DEEPEST_DENT * (1. + self.noise.value(angle)) / 2.;
        let reach = HALF_SIDE * (1. - dent) - depth;
        let shape = self.unit_shape(angle, self.roundness(depth));
        Point {
            x: CENTER + reach * shape.x,
            y: CENTER + reach * shape.y,
        }
    }

    pub fn foot(&self, angle: f64, depth: f64) -> f64 {
        let place = self.place(angle);
        let straight = HALF_SIDE * (1. - self.rounding);
        if place.along.abs() >= straight {
            return angle;
        }
        let stretch = straight / ((HALF_SIDE - depth) * (1. - self.roundness(depth)));
        let along = (place.along * stretch).clamp(-straight, straight);
        angle + (along - place.along) * TAU / self.length()
    }

    pub fn stops(&self, from: f64, to: f64) -> Vec<f64> {
        let (low, high) = (from.min(to), from.max(to));
        let bend = HALF_SIDE * self.rounding * QUARTER / 2. * TAU / self.length();
        let sides = (low / QUARTER).floor() as i32 - 1..=(high / QUARTER).ceil() as i32;
        let mut breaks = vec![low];
        breaks.extend(
            sides
                .map(|side| (f64::from(side) + 0.5) * QUARTER)
                .flat_map(|corner| [corner - bend, corner + bend])
                .filter(|angle| *angle > low && *angle < high),
        );
        breaks.push(high);

        let mut stops = vec![low];
        for ends in breaks.windows(2) {
            let length = ends[1] - ends[0];
            let steps = (length / LONGEST_STEP - 1e-9).ceil() as i32;
            stops.extend(
                (1..=steps).map(|step| ends[0] + length * f64::from(step) / f64::from(steps)),
            );
        }
        if from > to {
            stops.reverse();
        }
        stops
    }

    pub fn ruler(&self, depth: f64) -> Ruler {
        let point = |sample: usize| self.position(TAU * sample as f64 / SAMPLES as f64, depth);
        let mut distances = vec![0.];
        let mut distance = 0.;
        let mut before = point(0);
        for sample in 1..=SAMPLES {
            let after = point(sample);
            distance += (after.x - before.x).hypot(after.y - before.y);
            distances.push(distance);
            before = after;
        }
        Ruler(distances)
    }

    fn unit_shape(&self, angle: f64, roundness: f64) -> Point {
        let place = self.place(angle);
        let straight = HALF_SIDE * (1. - self.rounding);
        let flat = 1. - roundness;
        let (along, out) = if place.along.abs() < straight {
            (place.along / straight * flat, 1.)
        } else {
            let turn = if self.rounding > 0. {
                (place.along.abs() - straight) / (HALF_SIDE * self.rounding)
            } else {
                0.
            };
            (
                (flat + roundness * turn.sin()) * place.along.signum(),
                flat + roundness * turn.cos(),
            )
        };
        match place.side {
            0 => Point { x: along, y: -out },
            1 => Point { x: out, y: along },
            2 => Point { x: -along, y: out },
            _ => Point { x: -out, y: -along },
        }
    }

    fn place(&self, angle: f64) -> Place {
        let side = (angle / QUARTER).round();
        Place {
            side: (side as i32).rem_euclid(4),
            along: (angle - side * QUARTER) * self.length() / TAU,
        }
    }

    fn roundness(&self, depth: f64) -> f64 {
        let half = HALF_SIDE - depth;
        if self.rounding >= 1. {
            1.
        } else if half > 0. {
            (HALF_SIDE * self.rounding - depth).max(0.) / half
        } else {
            0.
        }
    }

    fn length(&self) -> f64 {
        HALF_SIDE * (8. * (1. - self.rounding) + TAU * self.rounding)
    }
}

impl Ruler {
    pub fn marks(&self, wanted: f64) -> Vec<f64> {
        (0..4)
            .flat_map(|side| {
                let (start, end) = (self.corner(side), self.corner(side + 1));
                let count = ((end - start) / wanted - TIE_MARGIN).round().max(1.);
                let period = (end - start) / count;
                (0..count as i32).map(move |index| start + period * f64::from(index))
            })
            .collect()
    }

    pub fn length(&self) -> f64 {
        self.0[SAMPLES]
    }

    pub fn angle_at(&self, distance: f64) -> f64 {
        let turns = (distance / self.length()).floor();
        let rest = distance - turns * self.length();
        let next = self
            .0
            .partition_point(|passed| *passed <= rest)
            .clamp(1, SAMPLES);
        let (before, after) = (self.0[next - 1], self.0[next]);
        let index = (next - 1) as f64 + (rest - before) / (after - before);
        TAU * (turns + index / SAMPLES as f64)
    }

    fn corner(&self, side: usize) -> f64 {
        let turns = (side / 4) as f64;
        self.0[SAMPLES_PER_HALF_SIDE * (2 * (side % 4) + 1)] + turns * self.length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(rounding: f64, wobble: f64, seed: u32) -> Outline {
        Outline::new(rounding, wobble, &mut Random::new(seed))
    }

    fn points(outline: &Outline, depth: f64) -> Vec<(f64, f64)> {
        (0..720)
            .map(|index| {
                let point = outline.position(TAU * f64::from(index) / 720., depth);
                (point.x - CENTER, point.y - CENTER)
            })
            .collect()
    }

    // 角丸もゆらぎも0のとき、輪郭は、どの深さでも角のとがった正方形である。
    #[test]
    fn outline_without_rounding_and_wobble_is_a_sharp_square_at_any_depth() {
        for depth in [0., 1., 20., 40.] {
            let half = HALF_SIDE - depth;
            let points = points(&outline(0., 0., 1), depth);

            assert!(
                points
                    .iter()
                    .all(|(x, y)| (x.abs().max(y.abs()) - half).abs() < 1e-9)
            );
            for corner in [(half, -half), (half, half), (-half, half), (-half, -half)] {
                assert!(
                    points
                        .iter()
                        .any(|(x, y)| (x - corner.0).hypot(y - corner.1) < 1e-9)
                );
            }
        }
    }

    // 角丸が最大のとき、輪郭は、中心を越えて裏返る深さでも円である。
    #[test]
    fn outline_with_full_rounding_is_a_circle_even_past_the_center() {
        for depth in [0., 20., 60., 100.] {
            let radius = (HALF_SIDE - depth).abs();

            assert!(
                points(&outline(1., 0., 1), depth)
                    .iter()
                    .all(|(x, y)| (x.hypot(*y) - radius).abs() < 1e-9)
            );
        }
    }

    // 角丸が途中の値のとき、角は辺の半分にその値を掛けた半径の円弧になる。
    #[test]
    fn rounding_sets_the_radius_of_the_corners() {
        let radius = HALF_SIDE * 0.25;
        let straight = HALF_SIDE - radius;
        let points = points(&outline(0.25, 0., 1), 0.);
        let corners: Vec<_> = points
            .iter()
            .filter(|(x, y)| x.abs() > straight && y.abs() > straight)
            .collect();

        assert!(!corners.is_empty());
        assert!(corners.iter().all(|(x, y)| {
            ((x.abs() - straight).hypot(y.abs() - straight) - radius).abs() < 1e-9
        }));
    }

    // ゆらぎが最大のとき、輪郭は元の正方形の内側にあり、へこみは2割までである。
    #[test]
    fn outline_with_full_wobble_stays_between_the_dent_limit_and_the_square() {
        for seed in 0..200 {
            let reaches: Vec<f64> = points(&outline(0., 1., seed), 0.)
                .iter()
                .map(|(x, y)| x.abs().max(y.abs()))
                .collect();

            assert!(
                reaches
                    .iter()
                    .all(|reach| { (HALF_SIDE * 0.8 - 1e-9..=HALF_SIDE + 1e-9).contains(reach) })
            );
            assert!(reaches.iter().any(|reach| *reach < HALF_SIDE - 1.));
        }
    }

    // 輪郭に沿って測った長さは、正方形では周の長さに、円では円周になる。
    #[test]
    fn ruler_measures_the_square_and_the_circle() {
        assert!((outline(0., 0., 1).ruler(0.).length() - 8. * HALF_SIDE).abs() < 1e-9);
        assert!((outline(1., 0., 1).ruler(0.).length() - TAU * HALF_SIDE).abs() < 0.01);
    }

    // 端数がちょうど半分になる間隔でも、目盛りの数は4辺で等しい。
    #[test]
    fn every_side_has_the_same_number_of_marks_when_the_fraction_is_a_half() {
        for width in [1., 2., 3., 4., 6., 8., 12., 16., 24.] {
            let ruler = outline(0., 0., 1).ruler(width / 2.);
            let marks = ruler.marks(width * 2.);

            for side in 0..4 {
                let sides = ruler.corner(side) - 1e-6..ruler.corner(side + 1) - 1e-6;
                let count = marks.iter().filter(|mark| sides.contains(mark)).count();
                assert_eq!(count, marks.len() / 4);
            }
        }
    }

    // 4つの角には、角丸とゆらぎによらず、必ず目盛りが付く。
    #[test]
    fn every_corner_has_a_mark() {
        for (rounding, wobble) in [(0., 0.), (0.5, 0.), (0., 1.), (1., 1.)] {
            let ruler = outline(rounding, wobble, 42).ruler(0.);
            let angles: Vec<f64> = ruler
                .marks(7.)
                .iter()
                .map(|mark| ruler.angle_at(*mark))
                .collect();

            for side in 0..4 {
                let corner = (f64::from(side) + 0.5) * QUARTER;
                assert!(angles.iter().any(|angle| (angle - corner).abs() < 1e-9));
            }
        }
    }
}
