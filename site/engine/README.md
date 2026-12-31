# ブラウザで動く音源

100種類の音と図を、`shared/keisan`・`instruments/`・画面のコードから、そのままWebAssembly（ブラウザで動く形式）に変換します。`node site/build.js` が呼びます。できたファイルはリポジトリに入れません。

`browser.patch` は、画面の土台（`instruments/piano/private-core`）をブラウザ向けにコンパイルするための差分です。元のファイルは変えず、`site/build/` に写したものへ当てます。変えるのは、OSの窓・CPU専用の命令・保存先のフォルダなど、ブラウザにない部分だけです。
