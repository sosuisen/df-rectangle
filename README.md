# Rectangle

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one rectangle. You choose the border, the fill and how round the corners are. The shape and the border can wobble, like a drawing by hand.

The name in the menu of the app is 「矩形」. The labels are in Japanese.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| 角丸 | `corner_rounding` | 0 to 1 | 0 | How round the corners are. With 0, the corners are sharp. With 1, the figure is a circle. |
| 枠線の種類 | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `None` | The kind of the border. |
| 枠線の太さ | `border_width` | 0.5 to 40 | 2 | The largest width of the border, in percent of the size of the figure. |
| 太さのゆらぎ | `width_wobble` | 0 to 1 | 0 | How much thinner the border can become. With 0, the width does not change. With 1, the thinnest part is 20% of the width. |
| 枠線の色 | `border_color` | a color | `000000ff` | The color and the opacity of the border. |
| 塗り | `fill_style` | `None`, `Solid` | `Solid` | Whether the rectangle has a fill. |
| 塗りの色 | `fill_color` | a color | `ffcc00ff` | The color and the opacity of the fill. |
| 輪郭のゆらぎ | `wobble` | 0 to 1 | 0 | How much the sides bend. With 0, they are straight. |
| シード | `seed` | a whole number | a random number | The same seed gives the same wobble. |

- The border and the fill cannot both be `None`. The app then shows an error.
- A `Double` border has two lines. Each line has the width of the border, and the gap has the same width. Above a width of 16, the inner line turns inside out. A wobble makes this start earlier. This is a part of the look.
- A `Dashed` or a `Dotted` border always has a dash or a dot at each corner.

The app stretches the figure to its frame. In a wide or a tall frame, the round corners become parts of an ellipse. The border stretches in the same way.

## Build and install

You need [Rust](https://rustup.rs/), installed with rustup.

```
cargo preview           # open a window that draws the rectangle
cargo test              # run the tests
cargo wasm              # build and check dist/df-rectangle.wasm
./install.sh            # macOS and Linux: copy the plugin file into the app
.\install.ps1           # Windows: copy the plugin file into the app
```

Start sss-zine again after you copy the file.

The rules of a drawing function are in [docs/rules.md](docs/rules.md).

## License

MIT. See [LICENSE](LICENSE).
