# Pit Stop

Pit Stop is a free break reminder for macOS that lives in the menu bar. When a break is due it dims the screen and offers a short drive through San José instead of a plain timer. The app is written in Swift (`app/`) and the driving game in Rust with Bevy (`game/`); the app runs the game as a separate program inside its own bundle.

## State

Early development. There is nothing to download yet.

## Build

Needs an Apple silicon Mac with macOS 14 or later, the Xcode command line tools and Rust.

```sh
./build.sh
```

This produces `build/Pit Stop.app`, signed ad hoc.

## Tests

```sh
./check.sh
```

Runs the Rust format check and tests, then the Swift tests. CI runs the same checks.

## Opening the app

The app is not notarized by Apple, so macOS blocks it the first time. Right-click `Pit Stop.app` and choose Open, or go to System Settings, Privacy & Security, and click Open Anyway.

## Data credits

- Road data: OpenStreetMap contributors, under the Open Database License (ODbL).
- Street data: City of San José open data portal.
- Building outlines: Santa Clara County.
- Elevation: USGS 3D Elevation Program.
