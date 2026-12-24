set -eu

pushd rs/wasm

cargo build --release --target wasm32-unknown-unknown

wasm-bindgen \
  ./target/wasm32-unknown-unknown/release/search_core.wasm \
  --target web \
  --out-dir pkg

wasm-opt ./pkg/search_core_bg.wasm \
  -O \
  --enable-simd \
  --enable-nontrapping-float-to-int \
  --enable-bulk-memory \
  --strip-debug \
  --strip-producers \
  --strip-dwarf \
  -o ./pkg/search_core_bg.opt.wasm

mv ./pkg/search_core_bg.opt.wasm ./pkg/search_core_bg.wasm

cp pkg/search_core.js ../../js/search
cp pkg/search_core.d.ts ../../js/search
cp pkg/search_core_bg.wasm ../../src

popd

pushd js
UUID_FALLBACK=1 vlt run bundle
cp -r dist/. ../src/
popd

if [ ! -s ./fonts/woff2/SymbolsNerdFontMono-Regular.woff2 ] ||
   [ ! -s ./fonts/woff2/OpenSans-BoldItalic.woff2 ] ||
   [ ! -s ./fonts/woff2/OpenSans-Italic.woff2 ] ||
   [ ! -s ./fonts/woff2/FiraCode-VF.woff2 ]; then
  ./fonts/download.sh
fi

pushd scss
vlt run build
cp -r dist/ ../src/css/
popd

SECONDS=0
mdbook build --dest-dir commentary
echo "\x1b[1;32m✔\x1b[0m \x1b[1;35mmdbook\x1b[0m Finished in \x1b[32m$SECONDS s\x1b[0m\n"

cp -r ./fonts/woff2 commentary

pushd commentary
cargo run --config ../rs/postprocess/.cargo/config.toml --release --manifest-path ../rs/postprocess/Cargo.toml -- --debug .
brotli searchindex.json
gzip --best --keep --no-name searchindex.json
popd

#pushd commentary
#rm ayu-highlight.css
#rm book.js
#rm clipboard.min.js
#rm elasticlunr.min.js
#rm fonts.css
#rm highlight.css
#rm highlight.js
#rm mark.min.js
#rm searcher.js
#rm searchindex.js
#rm searchindex.json
#rm toc.html
#rm toc.js
#rm tomorrow-night.css
#rm css/chrome.css
#rm css/variables.css
#rm -rf FontAwesome
#rm -rf fonts
#popd

echo '\n🐥 complete!'
