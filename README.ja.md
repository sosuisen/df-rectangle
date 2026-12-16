# 矩形

[English](README.md)

[sss-zine](https://github.com/sosuisen/sss-zine)の**描画関数**です。
矩形を描きます。枠線と塗り、角の丸みを選べます。

## フィールド

| ラベル | フィールド名 | 範囲 | 既定値 | 意味 |
| --- | --- | --- | --- | --- |
| 角丸 | `corner_rounding` | 0〜1 | 0 | 角の丸み。0なら直角、1なら円になります。 |
| 枠線の種類 | `border_style` | なし（`None`）、通常（`Solid`）、破線（`Dashed`）、点線（`Dotted`）、二重線（`Double`） | `None` | 枠線の種類。 |
| 枠線の太さ | `border_width` | 0.5〜40 | 2 | 枠線の太さ。絵の幅は100です。 |
| 太さのゆらぎ | `width_wobble` | 0〜1 | 0 | 枠線がどこまで細くなるか。1なら、太さの2割まで細くなります。 |
| 枠線の色 | `border_color` | 色 | `000000ff` | 枠線の色と不透明度。 |
| 塗り | `fill_style` | なし（`None`）、あり（`Solid`） | `Solid` | 塗りの有無。 |
| 塗りの色 | `fill_color` | 色 | `ffcc00ff` | 塗りの色と不透明度。 |
| 輪郭のゆらぎ | `wobble` | 0〜1 | 0 | 辺がどれだけ曲がるか。 |
| シード | `seed` | 整数 | ランダム | 同じシードからは、同じ絵ができます。 |

- 枠線の種類と塗りの両方を「なし」にはできません。
- 太い二重線では、内側の線が裏返ります。これも味です。
- アプリは、図を枠に合わせて伸び縮みさせます。枠を横に広げると、角も横長になり、左右の枠線が太くなります。

## ビルドとインストール

rustupで入れた[Rust](https://rustup.rs/)が要ります。

```
cargo preview           # 矩形を描く窓を開く
cargo test              # テストを実行する
cargo wasm              # dist/df-rectangle.wasmを作り、確かめる
./install.sh            # macOSとLinux: プラグインのファイルをアプリへ写す
.\install.ps1           # Windows: プラグインのファイルをアプリへ写す
```

ファイルを写したら、sss-zineを起動し直します。

描画関数の決まりは、[docs/rules.ja.md](docs/rules.ja.md)にあります。

## ライセンス

MITです。[LICENSE](LICENSE)を見てください。
