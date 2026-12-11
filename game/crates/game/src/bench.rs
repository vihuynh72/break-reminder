//! `--bench <seconds>`: the car drives itself, the picture is drawn off
//! screen as fast as it can be, and after a few seconds to settle the frames
//! of the next `<seconds>` are timed. Then one line goes to the log with the
//! frame times' percentiles, and the game exits. Other work on the machine
//! slows the slow frames most, so the 10th percentile is the steadiest.

use crate::{ipc, screen::Drawn, world::sky::Graphics, Args};
use bevy::prelude::*;
use std::sync::atomic::Ordering::Relaxed;

/// Seconds after `ready` before timing starts, for the car to get going and
/// the tiles around it to load.
const SETTLE: f64 = 5.0;

pub fn measure(
    args: Res<Args>,
    time: Res<Time<Real>>,
    graphics: Res<Graphics>,
    drawn: Res<Drawn>,
    mut start: Local<Option<f64>>,
    mut frames: Local<Vec<f64>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(seconds) = args.bench else {
        return;
    };
    if !ipc::READY.load(Relaxed) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let start = *start.get_or_insert(now + SETTLE);
    if now < start {
        return;
    }
    frames.push(time.delta_secs_f64() * 1000.0);
    if now - start < seconds {
        return;
    }
    let [p10, median, p95, p99, worst] = percentiles(&mut frames, [0.1, 0.5, 0.95, 0.99, 1.0]);
    info!(
        "bench {}x{} drawn {}x{} {:?} {}: {} frames, 10% {p10:.1} ms, median {median:.1} ms, 95% {p95:.1} ms, \
         99% {p99:.1} ms, worst {worst:.1} ms, {:.0} fps",
        args.size[0],
        args.size[1],
        drawn.0.x,
        drawn.0.y,
        graphics.0,
        if args.chase { "chase" } else { "seat" },
        frames.len(),
        frames.len() as f64 / (now - start),
    );
    exit.write(AppExit::Success);
}

/// The values below which each share of `values` lies.
fn percentiles<const N: usize>(values: &mut [f64], shares: [f64; N]) -> [f64; N] {
    values.sort_by(f64::total_cmp);
    let last = values.len().saturating_sub(1) as f64;
    shares.map(|s| {
        values
            .get((s * last).round() as usize)
            .copied()
            .unwrap_or(0.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_of_frame_times() {
        let mut ms: Vec<f64> = (1..=100).rev().map(f64::from).collect();
        assert_eq!(
            percentiles(&mut ms, [0.0, 0.5, 0.95, 1.0]),
            [1.0, 51.0, 95.0, 100.0]
        );
        assert_eq!(percentiles(&mut [], [0.5]), [0.0]);
    }
}
