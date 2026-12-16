//! A drawing function that draws a rectangle with a border, a fill and round corners.

mod curve;
mod line;
mod noise;
mod outline;
mod random;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Invalid, Seed, export};

use line::{Line, Width};
use outline::Outline;
use random::Random;

/// A rectangle with a border, a fill and round corners.
#[derive(Arguments)]
#[drawing_function(
    name = "矩形",
    description = "矩形を描きます。枠線と塗り、角の丸みを選べます。",
    plugin_version = 1
)]
pub struct Rectangle {
    #[field(label = "角丸", min = 0.0, max = 1.0, default = 0.0)]
    corner_rounding: f64,
    #[field(label = "枠線の種類", default = BorderStyle::None)]
    border_style: BorderStyle,
    #[field(label = "枠線の太さ", min = 0.5, max = 40.0, default = 2.0)]
    border_width: f64,
    #[field(label = "太さのゆらぎ", min = 0.0, max = 1.0, default = 0.0)]
    width_wobble: f64,
    #[field(label = "枠線の色", default = "000000ff")]
    border_color: Color,
    #[field(label = "塗り", default = FillStyle::Solid)]
    fill_style: FillStyle,
    #[field(label = "塗りの色", default = "ffcc00ff")]
    fill_color: Color,
    #[field(label = "輪郭のゆらぎ", min = 0.0, max = 1.0, default = 0.0)]
    wobble: f64,
    #[field(label = "シード")]
    seed: Seed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum BorderStyle {
    #[label("なし")]
    None,
    #[label("通常")]
    Solid,
    #[label("破線")]
    Dashed,
    #[label("点線")]
    Dotted,
    #[label("二重線")]
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Choice)]
enum FillStyle {
    #[label("なし")]
    None,
    #[label("あり")]
    Solid,
}

const SIZE: f64 = 100.;
const NOTHING_TO_DRAW: &str =
    "枠線の種類と塗りの両方を「なし」にはできません。どちらかを選んでください。";

impl Draw for Rectangle {
    fn draw(&self) -> Result<String, Invalid> {
        if self.border_style == BorderStyle::None && self.fill_style == FillStyle::None {
            return Err(Invalid::field(Self::FIELD.border_style, NOTHING_TO_DRAW)
                .and(Invalid::field(Self::FIELD.fill_style, NOTHING_TO_DRAW)));
        }

        let mut random = Random::new(self.seed.0);
        let outline = Outline::new(self.corner_rounding, self.wobble, &mut random);
        let fill = self.fill(&outline);
        let border = self.border(&outline, &mut random);
        Ok(format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="0 0 {SIZE} {SIZE}">{fill}{border}</svg>"#
        ))
    }
}

impl Rectangle {
    fn border_middle(&self) -> f64 {
        match self.border_style {
            BorderStyle::None => 0.,
            _ => self.border_width / 2.,
        }
    }

    fn fill(&self, outline: &Outline) -> String {
        match self.fill_style {
            FillStyle::None => String::new(),
            FillStyle::Solid => shape(&outline.path(self.border_middle()), self.fill_color),
        }
    }

    fn border(&self, outline: &Outline, random: &mut Random) -> String {
        let mut line = |gap| {
            let width = Width::new(self.border_width, self.width_wobble, random);
            Line::new(outline, self.border_middle() + gap, width)
        };
        let paths = match self.border_style {
            BorderStyle::None => vec![],
            BorderStyle::Solid => vec![line(0.).solid()],
            BorderStyle::Dashed => vec![line(0.).dashes()],
            BorderStyle::Dotted => vec![line(0.).dots()],
            BorderStyle::Double => {
                vec![line(0.).solid(), line(self.border_width * 2.).solid()]
            }
        };
        paths
            .iter()
            .map(|path| shape(path, self.border_color))
            .collect()
    }
}

fn shape(path: &str, color: Color) -> String {
    let Color {
        red,
        green,
        blue,
        opacity,
    } = color;
    format!(
        r##"<path d="{path}" fill="#{red:02x}{green:02x}{blue:02x}" fill-opacity="{:.3}"/>"##,
        f64::from(opacity) / 255.
    )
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
            border_color: Color::parse("000000ff").unwrap(),
            fill_style: FillStyle::Solid,
            fill_color: Color::parse("ffcc00ff").unwrap(),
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

    // 枠線と塗りの色と不透明度が、SVGに反映される。
    #[test]
    fn colors_and_opacities_appear_in_the_picture() {
        let svg = Rectangle {
            border_color: Color::parse("ff000080").unwrap(),
            fill_color: Color::parse("00ff0000").unwrap(),
            ..rectangle()
        }
        .draw()
        .unwrap();

        assert!(svg.contains(r##"fill="#ff0000" fill-opacity="0.502""##));
        assert!(svg.contains(r##"fill="#00ff00" fill-opacity="0.000""##));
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
        let outline = Outline::new(0., 0., &mut random);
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
}
