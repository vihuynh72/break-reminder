# Cars

Every car the player can drive is one entry in `cars.json`, one model in
`<id>/<id>.glb` built by the Blender scripts beside it, and one spec in
`game/crates/vehicle/src/cars/<id>.rs`. The game finds the driver's eye, the
mirrors, the gauges, the lamps and the moving parts by the names of nodes
and materials in the model, so a new car needs no game code. `coupe90` is the
reference for everything below; copy its scripts and change what differs.
What cars have in common is in `kit/`, a Python package the scripts import
from (`from kit.common import ...`); a car's own folder holds only what is its
own.

Cars are lookalikes with invented names: no logos, no badges, no maker or
model names anywhere, in the model, its scripts, the spec or the catalogue.

## The catalogue: `cars.json`

One list, read by the game (compiled in) and by the menu-bar app (from the
game's bundle). Its order is the order the player sees.

```json
{
  "id": "coupe90",
  "name": "Supero 3.0",
  "voice": "six-twin-turbo-90s",
  "paints": [
    { "name": "Red", "color": "#8a0a0a" },
    { "name": "Silver", "color": "#a7aaad" }
  ]
}
```

- `id`: lower case letters and digits, the same as the folder, the model's
  file name and the spec's `id`.
- `name`: the invented name the player sees.
- `voice`: the name of one of the engine voices in `VOICES` in
  `game/crates/game/src/sound/engine.rs`, such as `six-twin-turbo-90s`,
  `v6-mid`, `six-twin-turbo-awd` or `four-roadster`; a test checks it.
- `paints`: the body colors the player can choose, the first being the
  default, as sRGB hex. The model's own `paint` color is only for Blender.
- `fixture: true` marks a test car the player never sees.

## The spec: `game/crates/vehicle/src/cars/<id>.rs`

`pub fn spec() -> CarSpec`, with `id` set to the car's id; then add
`pub mod <id>;` and one arm to `spec()` in `cars/mod.rs`. Every field is
documented in `vehicle/src/spec.rs`; `cars/coupe90.rs` shows a whole car.

- Body axes: x right, y up, z back, origin at the center of mass. The axles'
  `z` set the weight split: a mid engine is a center of mass nearer the rear
  axle, nothing more.
- `gearbox.ratios`: first to top, as many as the car has.
- `drive`: `Drive::Rear`, `Drive::Front`, or `Drive::All { front, center }`,
  where `front` is the share of torque the center differential sends forward
  and `center` how it locks. `diff` is each driven axle's differential.
- No turbo: `turbo.max_boost_bar: 0.0` and `engine.na_fraction: 1.0`.
- The wheels in the model must sit where the spec puts them: a test checks
  `half_track`, the axles' `z` and the tire radius against the wheel nodes.

## The kit: `kit/`

| Module | What is in it |
|---|---|
| `scene` | An empty scene to start from, the driver's eye and head room, the export. |
| `common` | Materials; meshes, lofts, lathes, prisms and outlines; parts cut from the body's surface; curves. |
| `cage` | A body drawn as one closed cage of quads along smooth curves, and its subdivision into a skin. |
| `panels` | That skin cut into panels: gaps with rolled edges, openings with walls and lips, insets, all with the uncut skin's normals. |
| `ao` | The bake of ambient occlusion into vertex colors; `shade_car` does a whole car. |
| `glazing` | The windows, taken out of the body, with their black band and heater bars. |
| `mirrors` | The live mirrors' glass, aimed from the driver's eye, their housings and arms. |
| `gauges` | Dials with ticks and numerals, and their needles. |
| `cabin` | The roof's lining, seat sections, the six-speed gear lever, and the driver of the lighter versions. |
| `wheels` | One tire, five rims, hub, disc and caliper; `fit` makes a car's four wheel nodes and its calipers. Its own shade is baked into each wheel. |
| `lamps` | Pockets cut into the body along its skin; reflectors, projectors, round rear lamps and ribbed strips to set in them; clear and smoked covers; headlamps that pop up. `finish` makes the nodes the game lights. |
| `parts` | A plate in its recess, a finned recess under the bumper, exhaust tips. |
| `light` | The three lighter versions of a finished car (below), with `simplify`, which takes triangles away but keeps the lines between colors. |

The same scripts build the same file every time: walk Blender's faces and
edges in the mesh's own order, never in that of a Python set.

## The model: `<id>/<id>.glb`

Built with `blender -b -P assets/cars/<id>/build.py`, exported with
`kit.scene.export`: GLB, y up, modifiers applied, extras on (they carry the
custom properties below), the active vertex colors on.

### Units and axes

- Meters.
- In Blender: x right, y forward, z up. In the glTF: x right, y up, the car
  faces -z.
- The origin is on the ground at the car's center line, half way between the
  front and rear axles. At rest the wheel centers are a tire radius above it.
- Every node the game reads is at the top of the scene, never parented under
  another node: the game sets its transform in the car's frame.

### Nodes the game reads

| Node | Required | What it is |
|---|---|---|
| `wheel_fl` `wheel_fr` `wheel_rl` `wheel_rr` | yes | Tire, rim, hub and disc, from `kit/wheels.py`. Origin at the wheel's center, at x = ±`half_track`, y = tire radius, z = the axle's place. No rotation and a scale of 1: the game turns it about its y to steer and about its x to roll. Left wheels are mirrored in the mesh, not by a negative scale. Calipers do not turn, so they belong to the body. All of the rim wears `rim` or `rim_lip`, the rest `rubber` and `brake_disc`. |
| `driver_eye` | yes | An empty at the seated driver's eyes, left seat. The view from the seat and the mirrors' camera start here. |
| `head_room` | yes | An empty drawn as a cube: its location is the middle of the box the driver's eye can move in, its scale the box's half sizes. Every vertex of the car must be at least 5 cm outside the box, so the view never cuts into the trim; the eye must be inside it. |
| `steering_wheel` | yes | Origin at the wheel's center on the column axis, local +z along the column towards the driver. The game turns it about local z by the road wheels' angle times the steering ratio, from the rotation it has in the model. |
| `gear_lever` | no | Origin at the pivot, local +y up the lever, the knob about 0.17 m above the pivot. The game leans it through an H gate: reverse far left and forward, 1-2 left, 3-4 middle, 5-6 right, odd gears forward. |
| `needle_tach` `needle_speed` `needle_boost` | no | Gauge needles reading rpm / 1000, miles per hour and boost in bar. Origin on the pivot, pointing at the dial's lowest mark, local +z out of the dial towards the driver. Custom properties `min`, `max` and `sweep_deg`: a reading turns the needle clockwise as the driver sees it by `(value - min) / (max - min) * sweep_deg`. A car without a turbo has no boost gauge. |
| `mirror_left` `mirror_right` `mirror_center` | no | Each one flat quad of four corners, origin at its middle, facing the driver's eye and aimed so the eye sees behind the car (see `aim` in `kit/mirrors.py`). UVs from 0 to 1, u to the right and v up as the driver sees the glass. The game replaces its material with the live view; the left one shows twice and the right one three and a half times as wide as a flat mirror would. Housings are separate meshes. |
| `popup_left` `popup_right` | no | Pop-up headlamps, with their lenses (`lamp_head`) in them. Origin on the hinge, local +x along it, closed at rest, with vertex colors like the body. Custom property `open_deg`: while the headlights are on the game turns the node about its local x by that much (positive lifts its front), over 0.7 s, and back when they go off. |
| `lights_head` `lights_tail` `lights_brake` `lights_turn_left` `lights_turn_right` | yes | Lamp lenses, lit by their materials (below). The left turn signals must be in `lights_turn_left`. |

Every other node is drawn as it is; name them as you like (`body`,
`interior`, `glass`, ...).

### Lighter versions, for cars that others drive

`light.export` in `build.py` writes them beside the model, from the finished
car and its uncut skin:

| File | Triangles | Meshes | What it shows |
|---|---|---|---|
| `<id>-near.glb` | 20,000 | `body`, `glass`, `wheel_fl` ... `wheel_rr` | The car as it is, with seats, a dash and a driver behind real windows; most triangles at the tail and in the lamps. |
| `<id>-mid.glb` | 6,000 | `body`, `wheel_fl` ... `wheel_rr` | The skin with its lamps, plate, openings and windows painted on; wheels whose spokes the shader draws. |
| `<id>-far.glb` | 1,500 | `body` | The same with fewer, on its wheels. |

Headlamps that pop up are two more meshes in the first two, `popup_left` and
`popup_right`, which turn as the full model's do; in the last they are raised.
From the chase camera, in a picture 1,200 pixels high, `mid` looks like `near`
past 25 m and `far` like `mid` past 40 m.

They are laid out as traffic's cars are (`traffic_view/body.rs`), to be drawn
in the same material: one named `car`, positions, normals, uv, and colors as
floats, a corner's alpha being its surface's number there. Wheels stand where
the full model has them. The `body` node's custom property `plan` is the car's
line of the shader's table: its cabin, the doors' lines and the trunk's gap;
every mesh has body number 0. Only `glass`, the near version's windows, needs a
material one can see through, for that shader draws a cabin of its own behind
glass. A car's `layout.py` gives what `light` cannot see for itself: `WHEELS`,
`ARCH`, `DOORS`, `GATE` and `EYE`.

### Rims on their own

`kit/rims/<design>.glb` is each design of `kit/wheels.py` by itself: one node
`rim`, for the right side, its outside at +x, its origin at the wheel's
center. It takes the place of the `rim` and `rim_lip` pieces of any car's
wheel. The node and the cars' wheel nodes have the custom properties
`rim_radius` and `rim_width`: scale the rim along x by the widths' ratio and
across by the radii's, and on the left turn it half round about y.

### Materials the game reads

Principled BSDF only; colors as in `kit/common.py`.

- `paint`: the body color, shared by every painted part. The game sets its
  finish and its color from the catalogue's paints.
- `lamp_head`, `lamp_tail`, `lamp_brake`, `lamp_reverse`, `lamp_turn`: lamp
  lenses. Give them no emission; the game lights each lens on its own, in one
  even color, so what divides a lens or caps a bulb wears another material.
  Reverse lamps may be part of any node.
- `glass`: the windows, 0.45 alpha (at least 0.4: from outside a window
  lets through no more than 60% of the cabin), its tint the base color.
  One single-sided pane per window with its front face outward: the game
  gives the outside a reflection and the inside a faint tint, so a pane
  facing the driver, or a box of glass, looks wrong from both sides.
  A lamp's cover wears it too: its vertex colors' alpha thins the tint.
- `frit` and `heater_line`: the black band round the windscreen and the
  rear window, and the two bars that feed the rear window's heater, just inside
  the glass and seen from outside only. `glazing.marks(glass)` in `kit/glazing.py` makes them
  from the glass; join its object into the body. Every car has the band,
  and a car with a rear window its bars.
- `mirror_glass`: the mirror quads (the game replaces it).

### Look and cost

- Bake ambient occlusion into vertex colors with `kit/ao.py`, or the
  cabin is lit as brightly as the street.
- Cut lamps, plate and exhausts into the shell while it is whole, before the
  windows are taken out. Keep an uncut copy as the object `ref`, what lies on
  the paint as `skin` and what stands in the lamps as `lamp_units`:
  `ao.shade_car` bakes each by itself and joins them to `body`, with the uncut
  skin's normals, so that no cut shows in the paint's reflections.
- 70,000 to 80,000 triangles in all, a quarter of them in the wheels; no image
  textures.
- The cockpit is what the player looks at most: dash, gauges, wheel, lever,
  seats, pillars and mirrors must hold up from `driver_eye`.

## Checking a car

- `blender -b -P assets/cars/kit/render.py -- <out dir> <id>` draws the finished
  model from the game's chase camera, close up behind it, three-quarter from
  both ends, square from the side, one wheel, the driver's seat and both ends
  after dark, always from the same places, so that two versions can be laid
  side by side; it takes the path of any `.glb` too, a lighter version's as
  well. Its last picture lays the car's silhouettes over the published size of
  the kind of car it stands for (`kit/sizes.json`: length, width without
  mirrors, height with the roof up) and lists what differs, in millimeters.
- `cd game && cargo test -p pitstop-vehicle -p pitstop-game` checks every
  catalogue entry: a spec for each id, the wheels where the spec puts them,
  the eye inside a clear head room, the nodes and materials above.
- `cargo run -p pitstop-game -- --car <id>` drives it; add `--chase` for the
  outside view.
