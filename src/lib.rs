//! A drawing function that draws a rectangle with a border, a fill and round corners.

mod curve;
mod line;
mod noise;
mod outline;
mod random;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Frame, Invalid, Message, Seed, export};

use line::{Line, Width};
use outline::{Outline, Size};
use random::Random;

/// A rectangle with a border, a fill and round corners.
#[derive(Arguments)]
#[drawing_function(
    namespace = "sosuisen",
    name(en = "Rectangle", ja = "矩形"),
    description(
        en = "Draws a rectangle. Choose the border, the fill and the corner rounding.",
        ja = "矩形を描きます。枠線と塗り、角の丸みを選べます。"
    ),
    plugin_version = 1
)]
pub struct Rectangle {
    #[field(
        label(en = "Corner rounding", ja = "角丸"),
        min = 0.0,
        max = 1.0,
        default = 0.0
    )]
    corner_rounding: f64,
    #[field(label(en = "Border style", ja = "枠線の種類"), default = BorderStyle::None)]
    border_style: BorderStyle,
    #[field(
        label(en = "Border width", ja = "枠線の太さ"),
        min = 0.5,
        max = 10000.0,
        default = 2.0
    )]
    border_width: f64,
    #[field(
        label(en = "Width wobble", ja = "太さのゆらぎ"),
        min = 0.0,
        max = 1.0,
        default = 0.0
    )]
    width_wobble: f64,
    #[field(label(en = "Border color", ja = "枠線の色"), default = "000000")]
    border_color: Color,
    #[field(label(en = "Fill", ja = "塗り"), default = FillStyle::Solid)]
    fill_style: FillStyle,
    #[field(label(en = "Fill color", ja = "塗りの色"), default = "ffcc00")]
    fill_color: Color,
    #[field(
        label(en = "Outline wobble", ja = "輪郭のゆらぎ"),
        min = 0.0,
        max = 1.0,
        default = 0.0
    )]
    wobble: f64,
    #[field(label(en = "Seed", ja = "シード"))]
    seed: Seed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum BorderStyle {
    #[label(en = "None", ja = "なし")]
    None,
    #[label(en = "Solid", ja = "通常")]
    Solid,
    #[label(en = "Dashed", ja = "破線")]
    Dashed,
    #[label(en = "Dotted", ja = "点線")]
    Dotted,
    #[label(en = "Double", ja = "二重線")]
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum FillStyle {
    #[label(en = "None", ja = "なし")]
    None,
    #[label(en = "Filled", ja = "あり")]
    Solid,
}

const SIZE_WITHOUT_FRAME: Size = Size {
    width: 100.,
    height: 100.,
};
const WIDEST_BORDER_PART: f64 = 0.4;
fn nothing_to_draw() -> Message {
    Message::new()
        .en("The border style and the fill cannot both be None. Choose one of them.")
        .ja("枠線の種類と塗りの両方を「なし」にはできません。どちらかを選んでください。")
}

impl Draw for Rectangle {
    fn draw(&self) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(SIZE_WITHOUT_FRAME))
    }

    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(Size {
            width: frame.width(),
            height: frame.height(),
        }))
    }
}

impl Rectangle {
    fn check(&self) -> Result<(), Invalid> {
        if self.border_style == BorderStyle::None && self.fill_style == FillStyle::None {
            return Err(Invalid::field(Self::FIELD.border_style, nothing_to_draw())
                .and(Invalid::field(Self::FIELD.fill_style, nothing_to_draw())));
        }
        Ok(())
    }

    fn svg(&self, size: Size) -> String {
        let mut random = Random::new(self.seed.0);
        let outline = Outline::new(size, self.corner_rounding, self.wobble, &mut random);
        let widest = self
            .border_width
            .min(size.short_side() * WIDEST_BORDER_PART);
        let fill = self.fill(&outline, widest);
        let border = self.border(&outline, widest, &mut random);
        let Size { width, height } = size;
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">{fill}{border}</svg>"#
        )
    }

    fn fill(&self, outline: &Outline, widest: f64) -> String {
        let depth = match self.border_style {
            BorderStyle::None => 0.,
            _ => widest / 2.,
        };
        match self.fill_style {
            FillStyle::None => String::new(),
            FillStyle::Solid => shape(&outline.path(depth), self.fill_color),
        }
    }

    fn border(&self, outline: &Outline, widest: f64, random: &mut Random) -> String {
        let mut line = |gap| {
            let width = Width::new(widest, self.width_wobble, random);
            Line::new(outline, widest / 2. + gap, width)
        };
        let paths = match self.border_style {
            BorderStyle::None => vec![],
            BorderStyle::Solid => vec![line(0.).solid()],
            BorderStyle::Dashed => vec![line(0.).dashes()],
            BorderStyle::Dotted => vec![line(0.).dots()],
            BorderStyle::Double => {
                vec![line(0.).solid(), line(widest * 2.).solid()]
            }
        };
        paths
            .iter()
            .map(|path| shape(path, self.border_color))
            .collect()
    }
}

fn shape(path: &str, color: Color) -> String {
    let color = color.hex();
    format!(r##"<path d="{path}" fill="#{color}"/>"##)
}

export!(Rectangle);

#[cfg(test)]
mod tests {
    use super::*;

    const BORDER_STYLES: [BorderStyle; 5] = [
        BorderStyle::None,
        BorderStyle::Solid,
        BorderStyle::Dashed,
        BorderStyle::Dotted,
        BorderStyle::Double,
    ];

    fn rectangle() -> Rectangle {
        Rectangle {
            corner_rounding: 0.,
            border_style: BorderStyle::Solid,
            border_width: 2.,
            width_wobble: 0.,
            border_color: Color::parse("000000").unwrap(),
            fill_style: FillStyle::Solid,
            fill_color: Color::parse("ffcc00").unwrap(),
            wobble: 0.,
            seed: Seed(1),
        }
    }

    // 枠線の種類ごとに、決まった数の線が描かれる。
    #[test]
    fn each_border_style_draws_its_number_of_lines() {
        for (border_style, lines) in BORDER_STYLES.into_iter().zip([0, 1, 1, 1, 2]) {
            let svg = Rectangle {
                border_style,
                ..rectangle()
            }
            .draw()
            .unwrap();

            assert_eq!(svg.matches(r##"fill="#000000""##).count(), lines);
            assert_eq!(svg.matches("<path").count(), lines + 1);
        }
    }

    // 塗りが「なし」のとき、枠線だけが描かれる。
    #[test]
    fn rectangle_without_fill_draws_only_the_border() {
        let svg = Rectangle {
            fill_style: FillStyle::None,
            ..rectangle()
        }
        .draw()
        .unwrap();

        assert_eq!(svg.matches("<path").count(), 1);
        assert!(!svg.contains("#ffcc00"));
    }

    // 枠線と塗りの色が、SVGに反映される。
    #[test]
    fn colors_appear_in_the_picture() {
        let svg = Rectangle {
            border_color: Color::parse("ff0000").unwrap(),
            fill_color: Color::parse("00ff00").unwrap(),
            ..rectangle()
        }
        .draw()
        .unwrap();

        assert!(svg.contains(r##"fill="#ff0000""##));
        assert!(svg.contains(r##"fill="#00ff00""##));
    }

    // 枠線も塗りも「なし」のとき、両方のフィールドの検証エラーになる。
    #[test]
    fn rectangle_without_border_and_fill_is_an_error_of_both_fields() {
        let invalid = Rectangle {
            border_style: BorderStyle::None,
            fill_style: FillStyle::None,
            ..rectangle()
        }
        .draw()
        .unwrap_err();

        let names: Vec<&str> = invalid
            .errors()
            .iter()
            .map(|error| error.name.as_str())
            .collect();
        assert_eq!(names, ["border_style", "fill_style"]);
    }

    // 同じ値からは同じSVGができ、ゆらぎがあるとシードごとに違うSVGになる。
    #[test]
    fn same_values_give_the_same_picture_and_another_seed_gives_another() {
        let wobbly = |seed| {
            Rectangle {
                wobble: 1.,
                seed: Seed(seed),
                ..rectangle()
            }
            .draw()
            .unwrap()
        };

        assert_eq!(wobbly(42), wobbly(42));
        assert_ne!(wobbly(42), wobbly(43));
    }

    // 太さのゆらぎは、枠線だけを変え、塗りは変えない。
    #[test]
    fn width_wobble_changes_the_border_and_not_the_fill() {
        let shapes = |width_wobble| {
            let svg = Rectangle {
                width_wobble,
                ..rectangle()
            }
            .draw()
            .unwrap();
            svg.split("<path").map(str::to_owned).collect::<Vec<_>>()
        };
        let (plain, wobbly) = (shapes(0.), shapes(1.));

        assert_eq!(plain[1], wobbly[1]);
        assert_ne!(plain[2], wobbly[2]);
    }

    // 二重線の2本は、それぞれ別の形に太さがゆらぐ。
    #[test]
    fn the_two_lines_of_a_double_border_have_their_own_widths() {
        let mut random = Random::new(1);
        let outline = Outline::new(SIZE_WITHOUT_FRAME, 0., 0., &mut random);
        let mut line = || Line::new(&outline, 1., Width::new(2., 1., &mut random)).solid();

        assert_ne!(line(), line());
    }

    // 角丸を変えると、塗りと枠線の両方の形が変わる。
    #[test]
    fn corner_rounding_changes_both_the_fill_and_the_border() {
        let shapes = |corner_rounding| {
            let svg = Rectangle {
                corner_rounding,
                ..rectangle()
            }
            .draw()
            .unwrap();
            svg.split("<path").map(str::to_owned).collect::<Vec<_>>()
        };
        let (sharp, round) = (shapes(0.), shapes(0.5));

        assert_ne!(sharp[1], round[1]);
        assert_ne!(sharp[2], round[2]);
    }

    // 範囲の端の値をどう組み合わせても、無限大やNaNのない小さなSVGになる。
    #[test]
    fn every_mix_of_extreme_values_gives_a_small_finite_picture() {
        for border_style in BORDER_STYLES {
            for border_width in [0.5, 16., 40.] {
                for corner_rounding in [0., 0.01, 0.5, 1.] {
                    for (wobble, width_wobble) in [(0., 0.), (0., 1.), (1., 0.), (1., 1.)] {
                        for seed in [0, u32::MAX] {
                            let svg = Rectangle {
                                corner_rounding,
                                border_style,
                                border_width,
                                width_wobble,
                                wobble,
                                seed: Seed(seed),
                                ..rectangle()
                            }
                            .draw()
                            .unwrap();

                            assert!(!svg.contains("inf") && !svg.contains("NaN"));
                            assert!(svg.len() < 100_000);
                        }
                    }
                }
            }
        }
    }

    fn in_frame(rectangle: &Rectangle, width: f64, height: f64) -> String {
        rectangle
            .draw_in_frame(Frame::new(width, height).unwrap())
            .unwrap()
    }

    // 枠があるとき、SVGは枠と同じ大きさになる。小数の大きさでも同じである。
    #[test]
    fn picture_in_a_frame_has_the_size_of_the_frame() {
        let svg = in_frame(&rectangle(), 300.25, 40.);

        assert!(svg.contains(r#"width="300.25" height="40" viewBox="0 0 300.25 40""#));
    }

    // 枠がないときの絵は、100×100の枠の絵と同じである。
    #[test]
    fn picture_without_a_frame_is_the_one_of_a_frame_of_100() {
        assert_eq!(
            rectangle().draw().unwrap(),
            in_frame(&rectangle(), 100., 100.)
        );
    }

    // 横長の枠でも大きな枠でも、枠線の太さはどの辺でも指定した値である。
    #[test]
    fn border_keeps_its_width_in_every_frame() {
        let sharp = Rectangle {
            border_width: 10.,
            fill_style: FillStyle::None,
            ..rectangle()
        };
        for (width, height) in [(400., 100.), (100., 400.), (2000., 1000.)] {
            let svg = in_frame(&sharp, width, height);

            assert!(svg.contains(&format!("{:.3} 2.000", width - 2.)));
            assert!(svg.contains(&format!("{:.3} 12.000", width - 12.)));
        }
    }

    // 大きな枠では、枠線を40より太くできる。
    #[test]
    fn border_can_be_wider_than_40_in_a_large_frame() {
        let wide = Rectangle {
            border_width: 300.,
            ..rectangle()
        };

        assert!(in_frame(&wide, 1000., 1000.).contains("698.000 302.000"));
    }

    // 最大の枠でも、枠線は短い辺の4割まで太くできる。
    #[test]
    fn border_can_reach_two_fifths_of_the_largest_frame() {
        let wide = |border_width| {
            let rectangle = Rectangle {
                border_width,
                ..rectangle()
            };
            in_frame(&rectangle, 16384., 16384.)
        };

        assert_eq!(wide(6553.6), wide(10000.));
        assert_ne!(wide(6553.), wide(6553.6));
    }

    // 小さい枠では、枠線は短い辺の4割まで細くなる。
    #[test]
    fn border_is_at_most_two_fifths_of_the_short_side() {
        let wide = |border_width| {
            let rectangle = Rectangle {
                border_width,
                ..rectangle()
            };
            in_frame(&rectangle, 200., 10.)
        };

        assert_eq!(wide(4.), wide(40.));
        assert_ne!(wide(3.), wide(4.));
    }

    // 枠線も塗りも「なし」のときは、枠があっても検証エラーになる。
    #[test]
    fn rectangle_without_border_and_fill_is_an_error_in_a_frame_too() {
        let nothing = Rectangle {
            border_style: BorderStyle::None,
            fill_style: FillStyle::None,
            ..rectangle()
        };

        assert!(
            nothing
                .draw_in_frame(Frame::new(300., 200.).unwrap())
                .is_err()
        );
    }

    // どの枠でも、範囲の端の値から、無限大やNaNのない、1MiB未満の、いつも同じSVGになる。
    #[test]
    fn every_frame_gives_the_same_small_finite_picture() {
        for (width, height) in [
            (1., 1.),
            (16384., 1.),
            (1., 16384.),
            (16384., 16384.),
            (123.45, 67.89),
        ] {
            for border_style in BORDER_STYLES {
                for border_width in [0.5, 40., 10000.] {
                    for corner_rounding in [0., 0.5, 1.] {
                        for wobble in [0., 1.] {
                            let rectangle = Rectangle {
                                corner_rounding,
                                border_style,
                                border_width,
                                width_wobble: wobble,
                                wobble,
                                ..rectangle()
                            };
                            let svg = in_frame(&rectangle, width, height);

                            assert!(!svg.contains("inf") && !svg.contains("NaN"));
                            assert!(svg.len() < 1024 * 1024);
                            assert_eq!(svg, in_frame(&rectangle, width, height));
                        }
                    }
                }
            }
        }
    }
}
