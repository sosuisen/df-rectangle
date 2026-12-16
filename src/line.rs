use std::f64::consts::TAU;
use std::fmt::Write;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::outline::Outline;
use crate::random::Random;

const THINNEST: f64 = 0.2;
const RANGE_SAMPLES: i32 = 360;
const DASH_PERIOD: f64 = 5.;
const DASH_PART: f64 = 0.6;
const DOT_PERIOD: f64 = 2.;

pub struct Line<'a> {
    outline: &'a Outline,
    middle: f64,
    width: Width,
}

pub struct Width {
    widest: f64,
    wobble: f64,
    noise: Noise,
    lowest: f64,
    highest: f64,
}

#[derive(Clone, Copy)]
enum Edge {
    Outer,
    Inner,
}

impl Width {
    pub fn new(widest: f64, wobble: f64, random: &mut Random) -> Self {
        let noise = Noise::new([3., 4., 5., 7., 9.], random);
        let values = (0..RANGE_SAMPLES)
            .map(|sample| noise.value(TAU * f64::from(sample) / f64::from(RANGE_SAMPLES)));
        let (lowest, highest) = values.fold((1., -1.), |(lowest, highest), value| {
            (value.min(lowest), value.max(highest))
        });
        Self {
            widest,
            wobble,
            noise,
            lowest,
            highest,
        }
    }

    fn at(&self, angle: f64) -> f64 {
        let thinning = (self.noise.value(angle) - self.lowest) / (self.highest - self.lowest);
        self.widest * (1. - self.wobble * (1. - THINNEST) * thinning.clamp(0., 1.))
    }
}

impl<'a> Line<'a> {
    pub fn new(outline: &'a Outline, middle: f64, width: Width) -> Self {
        Self {
            outline,
            middle,
            width,
        }
    }

    pub fn solid(&self) -> String {
        let mut path = String::new();
        step_to(&mut path, 'M', self.point(Edge::Outer, 0.));
        self.follow(&mut path, Edge::Outer, 0., TAU);
        path.push('Z');
        step_to(&mut path, 'M', self.point(Edge::Inner, TAU));
        self.follow(&mut path, Edge::Inner, TAU, 0.);
        path.push('Z');
        path
    }

    pub fn dashes(&self) -> String {
        let ruler = self.outline.ruler(0.);
        let marks = ruler.marks(self.width.widest * DASH_PERIOD);
        let count = marks.len();
        let mut path = String::new();
        for (index, mark) in marks.iter().enumerate() {
            let before = match index {
                0 => marks[count - 1] - ruler.length(),
                _ => marks[index - 1],
            };
            let after = match marks.get(index + 1) {
                Some(next) => *next,
                None => marks[0] + ruler.length(),
            };
            let from = ruler.angle_at(mark - (mark - before) * DASH_PART / 2.);
            let to = ruler.angle_at(mark + (after - mark) * DASH_PART / 2.);
            let foot = |edge, angle| self.outline.foot(angle, self.depth(edge, angle));
            let (outer_from, outer_to) = (foot(Edge::Outer, from), foot(Edge::Outer, to));
            let (inner_from, inner_to) = (foot(Edge::Inner, from), foot(Edge::Inner, to));
            step_to(&mut path, 'M', self.point(Edge::Outer, outer_from));
            self.follow(&mut path, Edge::Outer, outer_from, outer_to);
            step_to(&mut path, 'L', self.point(Edge::Inner, inner_to));
            self.follow(&mut path, Edge::Inner, inner_to, inner_from);
            path.push('Z');
        }
        path
    }

    pub fn dots(&self) -> String {
        let ruler = self.outline.ruler(self.middle);
        let mut path = String::new();
        for mark in ruler.marks(self.width.widest * DOT_PERIOD) {
            let angle = ruler.angle_at(mark);
            let center = self.outline.position(angle, self.middle);
            let width = self.width.at(angle);
            let radius = width / 2.;
            let left = Point {
                x: center.x - radius,
                y: center.y,
            };
            step_to(&mut path, 'M', left);
            let _ = write!(
                path,
                "a{radius:.3} {radius:.3} 0 1 1 {width:.3} 0a{radius:.3} {radius:.3} 0 1 1 -{width:.3} 0Z"
            );
        }
        path
    }

    fn follow(&self, path: &mut String, edge: Edge, from: f64, to: f64) {
        trace(
            path,
            |angle| self.point(edge, angle),
            &self.outline.stops(from, to),
        );
    }

    fn point(&self, edge: Edge, angle: f64) -> Point {
        self.outline.position(angle, self.depth(edge, angle))
    }

    fn depth(&self, edge: Edge, angle: f64) -> f64 {
        let half = self.width.at(angle) / 2.;
        match edge {
            Edge::Outer => self.middle - half,
            Edge::Inner => self.middle + half,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline::Size;

    fn widths(wobble: f64, seed: u32) -> Vec<f64> {
        let width = Width::new(10., wobble, &mut Random::new(seed));
        (0..3600)
            .map(|index| width.at(f64::from(index).to_radians() / 10.))
            .collect()
    }

    fn with_line<T>(rounding: f64, widest: f64, wobble: f64, look: impl Fn(&Line) -> T) -> T {
        let mut random = Random::new(42);
        let size = Size {
            width: 100.,
            height: 100.,
        };
        let outline = Outline::new(size, rounding, wobble, &mut random);
        look(&Line::new(
            &outline,
            widest / 2.,
            Width::new(widest, wobble, &mut random),
        ))
    }

    // 太さのゆらぎが0のとき、太さはどこでも指定した値である。
    #[test]
    fn width_without_wobble_is_the_same_everywhere() {
        assert!(widths(0., 1).iter().all(|width| *width == 10.));
    }

    // 太さのゆらぎが最大のとき、太さは指定した値からその2割まで変わる。
    #[test]
    fn width_with_full_wobble_goes_from_the_given_value_to_a_fifth_of_it() {
        for seed in 0..200 {
            let widths = widths(1., seed);
            let thinnest = widths.iter().copied().fold(f64::INFINITY, f64::min);
            let widest = widths.iter().copied().fold(0., f64::max);

            assert!((thinnest - 2.).abs() < 0.01);
            assert!((widest - 10.).abs() < 0.01);
        }
    }

    // 線の外側の縁は、角丸とゆらぎによらず、絵の枠から2以上内側にある。
    #[test]
    fn outer_edge_keeps_a_margin_of_two_inside_the_picture() {
        for (rounding, wobble) in [(0., 0.), (0., 1.), (0.5, 1.), (1., 1.)] {
            with_line(rounding, 10., wobble, |line| {
                for degree in 0..360 {
                    let point = line.point(Edge::Outer, f64::from(degree).to_radians());
                    for value in [point.x, point.y] {
                        assert!((2. - 1e-9..=98. + 1e-9).contains(&value));
                    }
                }
            });
        }
    }

    // 破線と点線は、どの辺でも同じ数になり、少なくとも4つの角に1つずつある。
    #[test]
    fn dashes_and_dots_fit_on_each_side() {
        for (widest, dashes, dots) in [(0.7, 108, 272), (5., 16, 36), (40., 4, 4)] {
            with_line(0., widest, 0., |line| {
                assert_eq!(line.dashes().matches('M').count(), dashes);
                assert_eq!(line.dots().matches('M').count(), dots);
            });
        }
    }

    // 直角の矩形の破線は、辺に垂直に切れ、角ではL字形になる。
    #[test]
    fn dashes_of_a_sharp_rectangle_are_cut_straight_and_turn_at_the_corners() {
        with_line(0., 40., 0., |line| {
            let first = line.dashes().split('Z').next().unwrap().to_owned();

            assert!(first.starts_with("M69.200 2.000"));
            assert!(first.contains("98.000 2.000"));
            assert!(first.contains("98.000 30.800"));
            assert!(first.contains("L58.000 42.000"));
        });
        with_line(0., 2., 0., |line| {
            let second = line.dashes().split('Z').nth(1).unwrap().to_owned();

            assert!(second.starts_with("M98.000 8.720"));
            assert!(second.contains("L96.000 14.480"));
        });
    }
}
