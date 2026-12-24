//! The car rolling along: the roar and hiss of its tires on each kind of
//! road, the wind, the dots and rumble strips its wheels run over, and what
//! the walls beside it and a bridge overhead send back of its noise.

use super::dsp::*;
use super::traffic::SOUND;

/// How far off a wall beside the car or a bridge overhead is still heard, m.
pub const OPEN: f32 = 14.0;

/// The road under and around the car; pairs are its left and its right.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Road {
    /// The share of the wheels on concrete, and of the front and the rear
    /// ones on grass; the rest are on asphalt.
    pub concrete: f32,
    pub grass: [f32; 2],
    /// Shares of each side's wheels on a lane line's dots, and on the strip
    /// cut into the shoulder.
    pub dots: [f32; 2],
    pub strip: [f32; 2],
    /// How much of the car's noise a wall beside it and a bridge overhead
    /// send back, 0 at `OPEN` or beyond to 1 right against it, and how far
    /// off the three are, m.
    pub wall: [f32; 2],
    pub roof: f32,
    pub away: [f32; 3],
    /// How wet the road is, 0 to 1.
    pub wet: f32,
    /// How fast each side of the car drags along a wall, m/s.
    pub drags: [f32; 2],
}

impl Road {
    /// A share `s` of the way from this to `b`.
    pub fn lerp(&self, b: &Road, s: f32) -> Road {
        let m = |x: f32, y: f32| x + (y - x) * s;
        let pair = |x: [f32; 2], y: [f32; 2]| [m(x[0], y[0]), m(x[1], y[1])];
        Road {
            concrete: m(self.concrete, b.concrete),
            grass: pair(self.grass, b.grass),
            dots: pair(self.dots, b.dots),
            strip: pair(self.strip, b.strip),
            wall: pair(self.wall, b.wall),
            roof: m(self.roof, b.roof),
            away: std::array::from_fn(|i| m(self.away[i], b.away[i])),
            wet: m(self.wet, b.wet),
            drags: pair(self.drags, b.drags),
        }
    }
}

/// What rolling along makes at one ear.
#[derive(Clone, Copy)]
pub struct Rolling {
    /// Through the car's body.
    pub roar: f32,
    /// From the tread outside, and the air over the car.
    pub tread: f32,
    pub wind: f32,
}

/// Tires and wind, heard a little differently at either ear.
pub struct Tires {
    noise: [Noise; 2],
    roar: [Svf; 2],
    /// The air in the tires rings at one pitch whatever the speed.
    cavity: [Svf; 2],
    tread: [Svf; 2],
    wind: [Svf; 2],
    gust: Wander,
    /// The air breaking off the car in lumps, at each ear.
    buffet: [Wander; 2],
    /// Uneven ground.
    bumpy: Wander,
    /// Levels of the roar, tread and wind for this block, the wind at each ear.
    levels: [f32; 2],
    blows: [f32; 2],
}

impl Tires {
    pub fn new() -> Self {
        Self {
            noise: [Noise::new(77), Noise::new(79)],
            roar: [Svf::new(160.0, 0.6); 2],
            cavity: [Svf::new(CAVITY, 4.0); 2],
            tread: [Svf::new(1100.0, 0.8); 2],
            wind: [Svf::new(400.0, 0.5); 2],
            gust: Wander::new(3, 0.6, BLOCK_DT),
            buffet: [
                Wander::new(17, 9.0, BLOCK_DT),
                Wander::new(19, 9.0, BLOCK_DT),
            ],
            bumpy: Wander::new(7, 7.0, BLOCK_DT),
            levels: [0.0; 2],
            blows: [0.0; 2],
        }
    }

    /// Called once per block with the car's speed, m/s, and the share of its
    /// wheels on the ground.
    pub fn retune(&mut self, speed: f32, grounded: f32, road: &Road) {
        let (concrete, grass) = (road.concrete, (road.grass[0] + road.grass[1]) / 2.0);
        for ear in 0..2 {
            self.roar[ear].tune((100.0 + 3.0 * speed) * (1.0 - 0.35 * grass), 0.6);
            // Concrete sings higher than asphalt, grass only swishes, and
            // water hisses.
            let hz = 1000.0 + 450.0 * concrete + 900.0 * grass + 1300.0 * road.wet;
            self.tread[ear].tune(hz, 1.4 - 0.7 * road.wet);
            self.wind[ear].tune(wind_hz(speed), 0.5);
        }
        let bumpy = 1.0 + 0.7 * grass * self.bumpy.next();
        // The tires' roar rises slowly with speed and the wind's fast, so it
        // takes over at about 50 mph. Past `LOUDEST` neither gets louder, or
        // they would bury the engine: from there on the wind says how fast it
        // is by its pitch and by how it beats against the car.
        let v = held(speed) / 30.0;
        let beats = 0.08 + 0.4 * smoothstep(LOUDEST, 2.0 * LOUDEST, speed);
        let gust = 1.0 + 0.3 * self.gust.next();
        // The higher its pitch the louder the same air sounds.
        let pitch = (wind_hz(held(speed)) / wind_hz(speed)).powf(0.8);
        let wind = WIND * v * v * v.sqrt() * gust * pitch;
        self.blows =
            [0, 1].map(|ear| wind * (1.0 + 2.0 * beats * self.buffet[ear].next()).max(0.2));
        self.levels = [
            ROAR * v * grounded * bumpy * (1.0 + 0.3 * concrete + 0.4 * grass),
            TREAD
                * v
                * v.sqrt()
                * grounded
                * (1.0 + 0.9 * concrete - 0.6 * grass)
                * (1.0 + 2.5 * road.wet),
        ];
    }

    pub fn next(&mut self) -> [Rolling; 2] {
        std::array::from_fn(|ear| {
            let n = self.noise[ear].next();
            let roar = self.cavity[ear].peak(self.roar[ear].low(n), 2.2);
            Rolling {
                roar: roar * self.levels[0],
                tread: self.tread[ear].band(n) * self.levels[1],
                wind: self.wind[ear].band(self.noise[ear].next()) * self.blows[ear],
            }
        })
    }
}

/// The wind and the road grow louder up to about this speed, m/s: 85 mph.
const LOUDEST: f32 = 38.0;

/// `speed` as far as it still makes the road and the wind louder, m/s.
fn held(speed: f32) -> f32 {
    speed / (1.0 + (speed / LOUDEST).powi(6)).powf(1.0 / 6.0)
}

/// The pitch of the wind at `speed`, m/s.
fn wind_hz(speed: f32) -> f32 {
    250.0 + 12.0 * speed
}

/// Levels at 30 m/s.
const ROAR: f32 = 0.9;
const TREAD: f32 = 0.11;
const WIND: f32 = 0.9;
/// Hz
const CAVITY: f32 = 215.0;

/// Where the dots of a lane line are, from the start of one dash to the
/// next: four along the dash and a marker in the gap, m.
const DOTS: [f32; 5] = [1.22, 2.44, 3.66, 9.14, 14.63];
/// From one cut of a rumble strip to the next, m.
const CUT: f32 = 0.3;
/// How long the car's body rings after the last bump, s.
const RINGS: f32 = 0.2;

/// Dots and rumble strips under the wheels: each knocks on the car's body,
/// which answers with a thump and a slap.
pub struct Bumps {
    /// How far along the lane line's dots and the next of them, and how far
    /// from the strip's last cut, m.
    line: f32,
    dot: usize,
    cut: f32,
    kick: [f32; 2],
    thump: [Svf; 2],
    slap: [Svf; 2],
    left: f32,
}

impl Bumps {
    pub fn new() -> Self {
        Self {
            line: 0.0,
            dot: 0,
            cut: 0.0,
            kick: [0.0; 2],
            thump: [Svf::new(80.0, 1.6); 2],
            slap: [Svf::new(330.0, 1.2); 2],
            left: 0.0,
        }
    }

    /// The left and the right wheels' knocks at `speed`, m/s.
    pub fn next(&mut self, speed: f32, road: &Road) -> [f32; 2] {
        if road.dots != [0.0; 2] || road.strip != [0.0; 2] {
            self.left = RINGS;
        } else if self.left <= 0.0 {
            return [0.0; 2];
        }
        self.left -= DT;
        self.line += speed * DT;
        self.cut += speed * DT;
        let on_dot = self.line >= DOTS[self.dot];
        if on_dot {
            self.dot += 1;
            if self.dot == DOTS.len() {
                self.dot = 0;
                self.line -= DOTS[DOTS.len() - 1];
            }
        }
        let on_cut = self.cut >= CUT;
        if on_cut {
            self.cut -= CUT;
        }
        let hard = 0.3 + 0.7 * (speed / 30.0).min(1.2);
        std::array::from_fn(|side| {
            let kick = &mut self.kick[side];
            *kick *= 1.0 - DT / 0.002;
            if on_dot {
                *kick += road.dots[side] * hard * 1.3;
            }
            if on_cut {
                *kick += road.strip[side] * hard * 1.4;
            }
            self.thump[side].band(*kick) + 0.7 * self.slap[side].band(*kick)
        })
    }
}

/// The car's side dragging along a wall: sheet metal that catches and lets go
/// hundreds of times a second, more often the faster it goes.
pub struct Grind {
    /// How fast each side drags, m/s, and how hard it catches just now.
    drags: [f32; 2],
    catch: [f32; 2],
    uneven: Wander,
    noise: Noise,
    rub: [Svf; 2],
    sheet: [[Svf; 3]; 2],
}

/// The rings of the sheet metal, Hz, and how long and loud each is.
const SHEET: [(f32, f32, f32); 3] = [(430.0, 5.0, 1.0), (1180.0, 9.0, 0.8), (2650.0, 7.0, 0.5)];
/// Its level at `FAST` m/s.
const GRIND: f32 = 0.5;
const FAST: f32 = 25.0;

impl Grind {
    pub fn new() -> Self {
        Self {
            drags: [0.0; 2],
            catch: [0.0; 2],
            uneven: Wander::new(59, 13.0, DT),
            noise: Noise::new(61),
            rub: [Svf::new(900.0, 0.5); 2],
            sheet: [SHEET.map(|(hz, q, _)| Svf::new(hz, q)); 2],
        }
    }

    /// Called once per block with how fast each side drags, m/s.
    pub fn retune(&mut self, drags: [f32; 2]) {
        for (drag, to) in self.drags.iter_mut().zip(drags) {
            let k = pole(if to > *drag { 0.01 } else { 0.06 } / BLOCK as f32);
            ease(drag, to, k);
        }
    }

    /// The left and the right side's.
    pub fn next(&mut self) -> [f32; 2] {
        if self.drags[0].max(self.drags[1]) < 0.05 {
            return [0.0; 2];
        }
        let uneven = 1.0 + 0.6 * self.uneven.next();
        std::array::from_fn(|side| {
            let drag = self.drags[side];
            let level = GRIND * (drag / FAST).min(1.4).sqrt() * smoothstep(0.3, 4.0, drag) * uneven;
            let n = self.noise.next();
            // Each catch rings the sheet; between them it rubs.
            let often = (60.0 + 22.0 * drag) * DT;
            let catches = 0.5 + 0.5 * self.noise.next() < often;
            self.catch[side] = if catches {
                1.0
            } else {
                self.catch[side] * (1.0 - DT / 0.0012)
            };
            let hit = n * self.catch[side];
            let rings = self.sheet[side].iter_mut().zip(SHEET);
            let rings: f32 = rings
                .map(|(ring, (_, _, loud))| loud * ring.band(hit))
                .sum();
            level * (2.6 * rings + 0.5 * self.rub[side].band(n))
        })
    }
}

/// What the walls to the left and the right and a bridge overhead send back
/// of the car's own noise, a moment after it is made.
pub struct Echo {
    line: Delay,
    /// How loud each sends it back, and how many samples later.
    gain: [f32; 3],
    back: [f32; 3],
    dull: [Svf; 3],
}

impl Echo {
    pub fn new() -> Self {
        Self {
            line: Delay::new(2.1 * OPEN / SOUND),
            gain: [0.0; 3],
            back: [1.0; 3],
            dull: [Svf::new(2400.0, 0.6); 3],
        }
    }

    /// Called once per block.
    pub fn retune(&mut self, road: &Road) {
        let much = [road.wall[0], road.wall[1], road.roof];
        for (i, much) in much.into_iter().enumerate() {
            // One left behind fades from where it was, and a new one is
            // heard from where it is.
            if much > 0.0 {
                let there = 2.0 * road.away[i] / SOUND * RATE;
                if self.gain[i] < 1e-3 {
                    self.back[i] = there;
                }
                ease(&mut self.back[i], there, pole(0.08 / BLOCK as f32));
            }
            ease(&mut self.gain[i], much, pole(0.05 / BLOCK as f32));
        }
    }

    /// Takes the car's noise outside and returns what comes back to each ear.
    pub fn next(&mut self, noise: f32) -> [f32; 2] {
        let [left, right, over] = std::array::from_fn(|i| {
            if self.gain[i] < 1e-3 {
                return 0.0;
            }
            self.dull[i].low(self.line.back(self.back[i])) * self.gain[i]
        });
        // Between the road and a bridge it goes up and down a few times.
        self.line.push(noise + 0.7 * over);
        // A wall's comes round the car to the other side too.
        let [left, right] = [2.2 * left + 0.7 * right, 2.2 * right + 0.7 * left];
        [left + 1.4 * over, right + 1.4 * over]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strip_hums_and_dots_knock_in_fours() {
        // The loudness of the left wheels' knocks and how many there are in
        // the second it takes to go 30 m.
        let knocks = |road: Road| {
            let mut bumps = Bumps::new();
            let (mut count, mut above, mut slow) = (0, false, 0.0);
            for _ in 0..RATE as usize {
                let [left, right] = bumps.next(30.0, &road);
                assert_eq!(right, 0.0);
                ease(&mut slow, left.abs(), pole(0.004));
                let now = slow > if above { 0.004 } else { 0.02 };
                count += usize::from(now && !above);
                above = now;
            }
            count
        };
        let on = [1.0, 0.0];
        // Two dashes of four and two markers.
        let dots = knocks(Road {
            dots: on,
            ..Road::default()
        });
        assert!((9..=11).contains(&dots), "{dots}");
        // A cut every 0.3 m runs together into one hum.
        let strip = knocks(Road {
            strip: on,
            ..Road::default()
        });
        assert!((1..=2).contains(&strip), "{strip}");
        assert_eq!(knocks(Road::default()), 0);
    }

    #[test]
    fn a_wall_sends_the_noise_back_later_the_further_it_is() {
        let back = |road: Road| {
            let mut echo = Echo::new();
            for _ in 0..RATE as u32 / BLOCK {
                echo.retune(&road);
            }
            let ears: Vec<[f32; 2]> = (0..4000)
                .map(|i| echo.next(f32::from(u8::from(i == 0))))
                .collect();
            [0, 1].map(|ear| {
                let peak = |a: &usize, b: &usize| ears[*a][ear].total_cmp(&ears[*b][ear]);
                let at = (0..ears.len()).max_by(peak).unwrap();
                (at as f32 * DT * SOUND / 2.0, ears[at][ear])
            })
        };
        let wall = |much, away| Road {
            wall: [0.0, much],
            away: [0.0, away, 0.0],
            ..Road::default()
        };
        // 2 m and 7 m off to the right.
        let ([left, close], [_, far]) = (back(wall(0.8, 2.0)), back(wall(0.3, 7.0)));
        assert!((close.0 - 2.0).abs() < 0.1 && (far.0 - 7.0).abs() < 0.1);
        assert!(close.1 > 2.0 * far.1 && close.1 > 2.0 * left.1);
        // A bridge comes back to both ears.
        let [left, right] = back(Road {
            roof: 0.5,
            away: [0.0, 0.0, 5.0],
            ..Road::default()
        });
        assert!(left.1 > 0.0 && left == right);
    }
}
