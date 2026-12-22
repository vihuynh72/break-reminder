# Pit Stop

Pit Stop is a free break reminder for macOS that lives in the menu bar. When a break is due it dims the screen and offers a short drive through San José instead of a plain timer. The app is written in Swift (`app/`) and the driving game in Rust with Bevy (`game/`); the app runs the game as a separate program inside its own bundle.

## State

Early development. There is nothing to download yet.

## Build

Needs an Apple silicon Mac with macOS 14 or later, the Xcode command line tools and Rust.

```sh
./build.sh
```

This produces `build/Pit Stop.app`, signed ad hoc. It needs the map in `data/packs/downtown`, which the repository does not hold; `pitstop-bake` (`game/crates/bake`) makes it. `./build.sh --test-city` builds without it, and the game then draws a small test city.

## Tests

```sh
./check.sh
```

Runs the Rust format check and tests, then the Swift tests. CI runs the same checks.

## Requirements

- An Apple silicon Mac with macOS 14 or later.
- About 160 MB of disk space, plus about 150 MB of prepared graphics that macOS keeps in its cache.
- A new build prepares its graphics the first time the game starts, which can take about a minute. The menu-bar app tries to do this ahead of the first break.

## Opening the app

These steps are for a copy of the app that came from the internet or another Mac. It is not notarized by Apple, so macOS blocks it the first time ([Apple's instructions](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unidentified-developer-mh40616/mac)):

1. Open `Pit Stop.app`, and close the warning without moving the app to the Trash.
2. Open System Settings, choose Privacy & Security, and scroll down to Security.
3. Click Open Anyway. The button is there for about an hour after you tried to open the app.
4. Click Open Anyway again in the warning that follows, and enter your login password.

macOS then remembers the app, and it opens like any other. Only do this for a copy you trust.

## Removing the app

Untick Open at login in Settings if you ticked it, choose Quit Pit Stop from its menu, move `Pit Stop.app` to the Trash, and then delete what it saved, in Terminal:

```sh
rm -rf ~/Library/"Application Support/Pit Stop"                  # the car, where it is parked, and any map put there
defaults delete app.pitstop.PitStop                              # the settings
rm -rf "$(getconf DARWIN_USER_CACHE_DIR)"app.pitstop.PitStop*    # the prepared graphics
```

## Licenses and data

The code is under the MIT license (`LICENSE`). The map data is not: what is derived from OpenStreetMap is © [OpenStreetMap contributors](https://www.openstreetmap.org/copyright), under the [Open Database License](https://opendatacommons.org/licenses/odbl/1-0/) (ODbL). The other map layers keep their sources' terms:

- Street data: City of San José open data portal.
- Building outlines: Santa Clara County.
- Elevation: USGS 3D Elevation Program.

`assets/CREDITS.md` has the full credits. The app's menu has a Credits item, which also shows the licenses of the libraries the game is built from.
