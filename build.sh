#!/bin/sh
# Builds "build/Pit Stop.app": the Swift app plus the game, signed ad hoc. Apple silicon only.
#
#   ./build.sh               with the map in data/packs/downtown
#   ./build.sh --test-city   without it: the game draws its small test city
set -eu
cd "$(dirname "$0")"
command -v cargo >/dev/null || PATH="$HOME/.cargo/bin:$PATH"

case "${1-}" in
"")
	PACK=data/packs/downtown
	if [ ! -f "$PACK/manifest.json" ]; then
		echo "build.sh: the map is missing: there is no $PACK. Bake it with pitstop-bake," >&2
		echo "or run ./build.sh --test-city for a build with the small test city." >&2
		exit 1
	fi
	;;
--test-city) PACK= ;;
*)
	echo "usage: ./build.sh [--test-city]" >&2
	exit 2
	;;
esac

APP="build/Pit Stop.app"
TARGET=aarch64-apple-darwin

# The binaries must not name this machine's folders. Of several matching
# prefixes the last wins, so the home folder comes first.
SEP=$(printf '\037')
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=/home$SEP--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo$SEP--remap-path-prefix=$(pwd -P)=/pitstop"

(cd game && cargo build --release --locked -p pitstop-game --target "$TARGET")
(cd app && swift build -c release --arch arm64 --product PitStop)
SWIFT_BIN="$(cd app && swift build -c release --arch arm64 --show-bin-path)/PitStop"

rm -rf "$APP"
# The game is an agent app of its own inside the bundle, so macOS gives it no
# Dock icon or menu bar while it loads out of sight, yet lets it be active.
# App Nap would slow a load out of sight that takes longer than 30 s.
GAME="$APP/Contents/Helpers/pitstop-game.app"
mkdir -p "$APP/Contents/MacOS" "$GAME/Contents/MacOS" "$GAME/Contents/Resources"
cp "$SWIFT_BIN" "$APP/Contents/MacOS/PitStop"
cp "game/target/$TARGET/release/pitstop-game" "$GAME/Contents/MacOS/pitstop-game"
# Symbols name the folders the app was built in.
strip "$APP/Contents/MacOS/PitStop"
# They are also a third of the game, which macOS reads whole the first time
# it runs: about half a second of a first start.
strip "$GAME/Contents/MacOS/pitstop-game"
# The game finds these at ../Resources/assets from its own folder.
cp -R assets "$GAME/Contents/Resources/assets"
# Left by running the model scripts here; compiled Python names full paths.
find "$GAME/Contents/Resources/assets" \( -name __pycache__ -o -name .DS_Store \) -prune -exec rm -rf {} +
# The game finds the map at ../Resources/packs/downtown.
if [ -n "$PACK" ]; then
	mkdir -p "$GAME/Contents/Resources/packs"
	cp -R "$PACK" "$GAME/Contents/Resources/packs/downtown"
fi
# What the app's Credits window reads.
mkdir -p "$APP/Contents/Resources"
cp LICENSE assets/CREDITS.md assets/fonts/OFL.txt "$APP/Contents/Resources/"
python3 third-party/notices.py "$APP/Contents/Resources/THIRD-PARTY.txt"
cat > "$GAME/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key>
	<string>pitstop-game</string>
	<key>CFBundleIdentifier</key>
	<string>app.pitstop.PitStop.game</string>
	<key>CFBundleName</key>
	<string>Pit Stop</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>0.1.0</string>
	<key>CFBundleVersion</key>
	<string>0.1.0</string>
	<key>LSMinimumSystemVersion</key>
	<string>14.0</string>
	<key>NSAppSleepDisabled</key>
	<true/>
	<key>LSUIElement</key>
	<true/>
</dict>
</plist>
PLIST
cat > "$APP/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleExecutable</key>
	<string>PitStop</string>
	<key>CFBundleIdentifier</key>
	<string>app.pitstop.PitStop</string>
	<key>CFBundleName</key>
	<string>Pit Stop</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>CFBundleShortVersionString</key>
	<string>0.1.0</string>
	<key>CFBundleVersion</key>
	<string>0.1.0</string>
	<key>LSMinimumSystemVersion</key>
	<string>14.0</string>
	<key>LSUIElement</key>
	<true/>
</dict>
</plist>
PLIST

codesign --force --deep -s - "$APP"
codesign --verify --deep "$APP"
echo "Built $APP"
