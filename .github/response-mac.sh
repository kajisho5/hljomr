#!/bin/bash
# Invoked only by runway mac-release on its disposable macOS runner.
set -euo pipefail
: "${RUNNER_TEMP:?}" "${RW_NAME:?}" "${GITHUB_WORKSPACE:?}"
[[ "$RUNNER_OS" == macOS && "$RW_NAME" == Nocturne-Response ]]
cd "$GITHUB_WORKSPACE"
# No signing material is needed by VOLUND or the tests.
unset ASC_KEY_ID ASC_ISSUER_ID ASC_KEY_P8_BASE64 HANGER_TOKEN SIGNING_KEY_PASSWORD APPLE_TEAM_ID RW_IDENTITY
export RUSTUP_TOOLCHAIN=1.99.0 MACOSX_DEPLOYMENT_TARGET=11.0 CARGO_INCREMENTAL=0
revision=335d1e142cb676ce9213381e833356955d8b34fe
tool=$(mktemp -d "$RUNNER_TEMP/response-volund.XXXXXX")
git -C "$tool" init -q
git -C "$tool" fetch --depth 1 https://github.com/kajisho5/volund.git "$revision"
git -C "$tool" checkout -q --detach FETCH_HEAD
[[ "$(git -C "$tool" rev-parse HEAD)" == "$revision" ]]
rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal
rustup target add x86_64-apple-darwin aarch64-apple-darwin
cargo build --locked --manifest-path "$tool/Cargo.toml" --bin volund
export PATH="$tool/target/debug:$PATH"
py=python3
if ! "$py" -c 'import tomllib' 2>/dev/null; then
  py=$(find "$RUNNER_TOOL_CACHE/Python" -path '*/bin/python3' | sort -V | tail -1)
fi
"$py" -c 'import tomllib'
project=instruments/piano/nocturne-response
(
  cd "$project"
  volund check
  volund forge
  git diff --exit-code -- volund.lock Cargo.lock
  for ext in vst3 clap component; do
    plugin="build/Nocturne Response.$ext"
    lipo "$plugin/Contents/MacOS/Nocturne Response" -verify_arch x86_64 arm64
    codesign --force --sign - --timestamp=none "$plugin"
    codesign --verify --strict "$plugin"
  done
  volund temper --quick
  cp build/temper/report.json build/temper-quick.json
  for rate in 11025 22050 32000; do
    volund '@host' "$PWD/build/Nocturne Response.clap" S03 --rate "$rate" --lang en |
      "$py" -c 'import sys,json; sys.exit(json.load(sys.stdin)["state"] != "passed")'
  done
  export VOLUND_AU_VALIDATOR=/usr/bin/auval
  test -x "$VOLUND_AU_VALIDATOR"
  volund temper --only F03
)
"$py" -B -m unittest discover -s "$project/updater"
"$py" -I .github/pack-response.py
# Runway copies the signed bundles into this directory in the next step.
# Put only documentation and the opt-in updater there. Never copy test binaries.
stage="$RUNNER_TEMP/stage/$RW_NAME"
mkdir -p "$stage/instruments/piano" "$stage/updater"
cp LICENSE NOTICE "$project/README.md" "$stage/"
cp -R instruments/piano/licenses "$stage/instruments/piano/"
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$stage/rust-standard-library.html"
cp "$project/updater/update.py" "$project/updater/README.md" "$stage/updater/"
git rev-parse HEAD > "$stage/SOURCE.txt"
