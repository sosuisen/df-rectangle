use std::f64::consts::TAU;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::random::Random;

const WIDEST_MARGIN: f64 = 2.;
const MARGIN_PART: f64 = 0.02;
const QUARTER: f64 = TAU / 4.;
const LONGEST_STEP: f64 = TAU / 48.;
const DEEPEST_DENT: f64 = 0.2;
const TIE_MARGIN: f64 = 1e-6;
const SAMPLES_PER_HALF_SIDE: usize = 90;
const SAMPLES: usize = SAMPLES_PER_HALF_SIDE * 8;
const MOST_MARKS: f64 = 4000.;

#[derive(Clone, Copy)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

pub struct Outline {
    size: Size,
    half_width: f64,
    half_height: f64,
    radius: f64,
    wobble: f64,
    noise: Noise,
}

pub struct Ruler {
    angles: Vec<f64>,
    distances: Vec<f64>,
}

struct Place {
    side: i32,
    along: f64,
}

impl Size {
    pub fn short_side(self) -> f64 {
        self.width.min(self.height)
    }
}

impl Outline {
    pub fn new(size: Size, rounding: f64, wobble: f64, random: &mut Random) -> Self {
        let margin = (size.short_side() * MARGIN_PART).min(WIDEST_MARGIN);
        Self {
            size,
            half_width: size.width / 2. - margin,
            half_height: size.height / 2. - margin,
            radius: (size.short_side() / 2. - margin) * rounding,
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
        let dent =
            self.short_half() * self.wobble * DEEPEST_DENT * (1. + self.noise.value(angle)) / 2.;
        let place = self.place(angle);
        let (along, out) = self.inset(&place, depth, dent);
        let (x, y) = match place.side.rem_euclid(4) {
            0 => (along, -out),
            1 => (out, along),
            2 => (-along, out),
            _ => (-out, -along),
        };
        Point {
            x: self.size.width / 2. + x,
            y: self.size.height / 2. + y,
        }
    }

    pub fn foot(&self, angle: f64, depth: f64) -> f64 {
        let place = self.place(angle);
        let (half, _) = self.halves(place.side);
        let straight = half - self.radius;
        if self.is_fully_round() || place.along.abs() >= straight {
            return angle;
        }
        let stretch = straight / ((half - depth) * (1. - self.roundness(half, depth)));
        let along = (place.along * stretch).clamp(-straight, straight);
        angle + (along - place.along) * TAU / self.length()
    }

    pub fn stops(&self, from: f64, to: f64) -> Vec<f64> {
        let (low, high) = (from.min(to), from.max(to));
        let bend = self.radius * QUARTER / 2. * TAU / self.length();
        let sides = (low / QUARTER).floor() as i32 - 1..=(high / QUARTER).ceil() as i32;
        let mut breaks = vec![low];
        breaks.extend(
            sides
                .map(|side| self.corner(side))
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
        let angles: Vec<f64> = (0..=SAMPLES)
            .map(|sample| self.sample_angle(sample))
            .collect();
        let mut distances = vec![0.];
        let mut distance = 0.;
        let mut before = self.position(angles[0], depth);
        for angle in &angles[1..] {
            let after = self.position(*angle, depth);
            distance += (after.x - before.x).hypot(after.y - before.y);
            distances.push(distance);
            before = after;
        }
        Ruler { angles, distances }
    }

    fn inset(&self, place: &Place, depth: f64, dent: f64) -> (f64, f64) {
        let (along_half, out_half) = self.halves(place.side);
        let straight = along_half - self.radius;
        let sign = place.along.signum();
        let (along, out) = if place.along.abs() < straight {
            ((place.along / straight, 0.), (1., 1.))
        } else {
            let turn = if self.radius > 0. {
                (place.along.abs() - straight) / self.radius
            } else {
                0.
            };
            ((sign, sign * turn.sin()), (1., turn.cos()))
        };
        (
            self.reach(along_half, depth, dent, along),
            self.reach(out_half, depth, dent, out),
        )
    }

    fn reach(&self, half: f64, depth: f64, dent: f64, (flat, round): (f64, f64)) -> f64 {
        if self.is_fully_round() {
            return flat * (half - self.radius) + round * (self.radius - dent - depth);
        }
        let roundness = self.roundness(half, depth);
        (half - dent - depth) * (flat * (1. - roundness) + round * roundness)
    }

    fn roundness(&self, half: f64, depth: f64) -> f64 {
        if half > depth {
            (self.radius - depth).max(0.) / (half - depth)
        } else {
            0.
        }
    }

    fn is_fully_round(&self) -> bool {
        self.radius >= self.short_half()
    }

    fn place(&self, angle: f64) -> Place {
        let before = (angle / QUARTER).floor() as i32;
        let side = if angle < self.corner(before) {
            before
        } else {
            before + 1
        };
        Place {
            side,
            along: (angle - f64::from(side) * QUARTER) * self.length() / TAU,
        }
    }

    fn corner(&self, side: i32) -> f64 {
        let (half, _) = self.halves(side);
        let reach = half - self.radius + self.radius * QUARTER / 2.;
        f64::from(side) * QUARTER + reach * TAU / self.length()
    }

    fn halves(&self, side: i32) -> (f64, f64) {
        if side % 2 == 0 {
            (self.half_width, self.half_height)
        } else {
            (self.half_height, self.half_width)
        }
    }

    fn short_half(&self) -> f64 {
        self.half_width.min(self.half_height)
    }

    fn length(&self) -> f64 {
        4. * (self.half_width + self.half_height - 2. * self.radius) + TAU * self.radius
    }

    fn sample_angle(&self, sample: usize) -> f64 {
        let side = (sample / (2 * SAMPLES_PER_HALF_SIDE)) as i32;
        let rest = sample % (2 * SAMPLES_PER_HALF_SIDE);
        let (middle, corner) = (f64::from(side) * QUARTER, self.corner(side));
        let part = |count: usize| count as f64 / SAMPLES_PER_HALF_SIDE as f64;
        if rest < SAMPLES_PER_HALF_SIDE {
            middle + (corner - middle) * part(rest)
        } else {
            corner + (middle + QUARTER - corner) * part(rest - SAMPLES_PER_HALF_SIDE)
        }
    }
}

impl Ruler {
    pub fn marks(&self, wanted: f64) -> Vec<f64> {
        let wanted = wanted.max(self.length() / MOST_MARKS);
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
        self.distances[SAMPLES]
    }

    pub fn angle_at(&self, distance: f64) -> f64 {
        let turns = (distance / self.length()).floor();
        let rest = distance - turns * self.length();
        let next = self
            .distances
            .partition_point(|passed| *passed <= rest)
            .clamp(1, SAMPLES);
        let (before, after) = (self.distances[next - 1], self.distances[next]);
        let (from, to) = (self.angles[next - 1], self.angles[next]);
        TAU * turns + from + (to - from) * (rest - before) / (after - before)
    }

    fn corner(&self, side: usize) -> f64 {
        let turns = (side / 4) as f64;
        self.distances[SAMPLES_PER_HALF_SIDE * (2 * (side % 4) + 1)] + turns * self.length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF_SIDE: f64 = 48.;

    fn outline(rounding: f64, wobble: f64, seed: u32) -> Outline {
        outline_in(100., 100., rounding, wobble, seed)
    }

    fn outline_in(width: f64, height: f64, rounding: f64, wobble: f64, seed: u32) -> Outline {
        let size = Size { width, height };
        Outline::new(size, rounding, wobble, &mut Random::new(seed))
    }

    fn points(outline: &Outline, depth: f64) -> Vec<(f64, f64)> {
        (0..720)
            .map(|index| {
                let point = outline.position(TAU * f64::from(index) / 720., depth);
                (
                    point.x - outline.size.width / 2.,
                    point.y - outline.size.height / 2.,
                )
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

    // 横長でも縦長でも、角は、短い辺の半分に角丸を掛けた半径の円弧である。
    #[test]
    fn corners_stay_parts_of_a_circle_in_a_wide_and_a_tall_frame() {
        for (width, height) in [(400., 100.), (100., 400.)] {
            for rounding in [0.5, 1.] {
                let radius = HALF_SIDE * rounding;
                let (flat_x, flat_y) = (width / 2. - 2. - radius, height / 2. - 2. - radius);
                let points = points(&outline_in(width, height, rounding, 0., 1), 0.);
                let corners: Vec<_> = points
                    .iter()
                    .filter(|(x, y)| x.abs() > flat_x && y.abs() > flat_y)
                    .collect();

                assert!(corners.len() > 20);
                assert!(corners.iter().all(|(x, y)| {
                    ((x.abs() - flat_x).hypot(y.abs() - flat_y) - radius).abs() < 1e-9
                }));
            }
        }
    }

    // 横長の枠でも、深さは、どの辺でも同じ幅だけ内側に入る。
    #[test]
    fn depth_is_the_same_distance_on_every_side_of_a_wide_frame() {
        for rounding in [0., 0.5, 1.] {
            let points = points(&outline_in(400., 100., rounding, 0., 1), 10.);
            let right = points.iter().map(|(x, _)| *x).fold(0., f64::max);
            let bottom = points.iter().map(|(_, y)| *y).fold(0., f64::max);

            assert!((right - 188.).abs() < 1e-9);
            assert!((bottom - 38.).abs() < 1e-9);
        }
    }

    // ゆらぎのへこみは、横長の枠でも、短い辺の半分の2割までである。
    #[test]
    fn wobble_of_a_wide_frame_is_limited_by_the_short_side() {
        for (x, y) in points(&outline_in(1000., 100., 0., 1., 7), 0.) {
            let dent = (498. - x.abs()).min(HALF_SIDE - y.abs());

            assert!((-1e-9..=HALF_SIDE * 0.2 + 1e-9).contains(&dent));
        }
    }

    // 横長の枠では、長い辺の目盛りが短い辺より多く、間隔はほぼ同じである。
    #[test]
    fn marks_of_a_wide_frame_have_about_the_same_gap_on_every_side() {
        let ruler = outline_in(400., 100., 0., 0., 1).ruler(0.);
        let marks = ruler.marks(4.);

        assert_eq!(marks.len(), 2 * (99 + 24));
        assert!(
            marks
                .windows(2)
                .all(|pair| (pair[1] - pair[0] - 4.).abs() < 0.01)
        );
    }

    // 大きな枠でも、目盛りの数は上限を大きく超えない。
    #[test]
    fn marks_of_the_largest_frame_stay_under_the_limit() {
        for (width, height) in [(16384., 16384.), (16384., 1.)] {
            let marks = outline_in(width, height, 0., 0., 1).ruler(0.).marks(0.1);

            assert!((3900..=4004).contains(&marks.len()));
        }
    }
}
