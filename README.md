# Rectangle

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws a rectangle with a border, a fill and round corners.

The name in the menu of the app is 「矩形」. The labels are in Japanese.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| 角丸 | `corner_rounding` | 0 to 1 | 0 | How round the corners are. With 0, they are sharp. With 1, the figure is a circle. |
| 枠線の種類 | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `None` | The kind of the border. |
| 枠線の太さ | `border_width` | 0.5 to 40 | 2 | The width of the border. The picture is 100 wide. |
| 太さのゆらぎ | `width_wobble` | 0 to 1 | 0 | How much thinner the border can become. With 1, it goes down to a fifth of the width. |
| 枠線の色 | `border_color` | a color | `000000ff` | The color and the opacity of the border. |
| 塗り | `fill_style` | `None`, `Solid` | `Solid` | With or without a fill. |
| 塗りの色 | `fill_color` | a color | `ffcc00ff` | The color and the opacity of the fill. |
| 輪郭のゆらぎ | `wobble` | 0 to 1 | 0 | How much the sides bend. |
| シード | `seed` | a whole number | random | The same seed gives the same picture. |

- The border and the fill cannot both be `None`.
- The inner line of a wide double border turns inside out. This is a part of the look.
- The app stretches the figure to its frame. In a wide frame, the corners become wide too, and the border is thicker on the left and the right.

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
