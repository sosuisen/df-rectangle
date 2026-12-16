use std::fmt::Write;

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub fn trace(path: &mut String, curve: impl Fn(f64) -> Point, stops: &[f64]) {
    for ends in stops.windows(2) {
        let (from, to) = (ends[0], ends[1]);
        let start = curve(from);
        let third = curve(from + (to - from) / 3.);
        let two_thirds = curve(from + (to - from) * 2. / 3.);
        let end = curve(to);
        let handle = |near: f64, second: f64, third: f64, far: f64| {
            (-5. * near + 18. * second - 9. * third + 2. * far) / 6.
        };
        let _ = write!(
            path,
            "C{:.3} {:.3} {:.3} {:.3} {:.3} {:.3}",
            handle(start.x, third.x, two_thirds.x, end.x),
            handle(start.y, third.y, two_thirds.y, end.y),
            handle(end.x, two_thirds.x, third.x, start.x),
            handle(end.y, two_thirds.y, third.y, start.y),
            end.x,
            end.y,
        );
    }
}

pub fn step_to(path: &mut String, command: char, point: Point) {
    let _ = write!(path, "{command}{:.3} {:.3}", point.x, point.y);
}
