# Rectangle

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one rectangle. You choose the border, the fill and how round the corners are. The shape and the border can wobble, like a drawing by hand.

The name in the menu of the app is 「矩形」. The labels are in Japanese.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| 角丸 | `corner_rounding` | 0 to 1 | 0 | How round the corners are. With 0, the corners are sharp. With 1, the short sides become half circles. In a square frame, the figure is a circle. |
| 枠線の種類 | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `None` | The kind of the border. |
| 枠線の太さ | `border_width` | 0.5 to 6553.6 | 2 | The largest width of the border, in pixels of the sheet. It is never more than 40% of the short side of the frame. The range ends at 40% of the largest frame. |
| 太さのゆらぎ | `width_wobble` | 0 to 1 | 0 | How much thinner the border can become. With 0, the width does not change. With 1, the thinnest part is 20% of the width. |
| 枠線の色 | `border_color` | a color | `000000ff` | The color and the opacity of the border. |
| 塗り | `fill_style` | `None`, `Solid` | `Solid` | Whether the rectangle has a fill. |
| 塗りの色 | `fill_color` | a color | `ffcc00ff` | The color and the opacity of the fill. |
| 輪郭のゆらぎ | `wobble` | 0 to 1 | 0 | How much the sides bend. With 0, they are straight. |
| シード | `seed` | a whole number | a random number | The same seed gives the same wobble. |

- The border and the fill cannot both be `None`. The app then shows an error.
- A `Double` border has two lines. Each line has the width of the border, and the gap has the same width. When the width is more than about a sixth of the short side of the frame, the inner line turns inside out. A wobble makes this start earlier. This is a part of the look.
- A `Dashed` or a `Dotted` border always has a dash or a dot at each corner.

## The size of the frame

The figure is drawn again for the size of its frame.

- **A wide or a tall frame:** The sides get longer. The round corners stay parts of a circle. Their radius comes from the short side.
- **A large frame:** The border keeps its width. A dashed or a dotted border gets more dashes or dots. There are at most about 4,000 of them. In a larger frame, they are farther apart, and the dashes are longer.
- **A small frame:** The border becomes thinner when it is more than 40% of the short side.
- **The wobble:** The sides bend by at most 10% of the short side. The number of waves around the figure is the same in every frame.

A new figure starts with a frame of 100×100. While you drag a handle, the app stretches the figure. It is drawn again when you let go.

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
