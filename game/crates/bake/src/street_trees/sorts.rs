//! What sorts of tree stand along San José's streets, and the dice that pick
//! among them: each roll hangs on a place alone, so the same place always gets
//! the same tree.

use glam::DVec2;
use pitstop_map::tile::TreeKind::{self, Broadleaf, Conifer, Cypress, Palm};

/// A kind of tree as San José's list has it: its share of the street trees,
/// and the height and crown, m, that a quarter, half and three quarters of
/// its trees stay under.
pub(super) struct Sort {
    pub(super) kind: TreeKind,
    pub(super) share: f64,
    pub(super) height: [f64; 3],
    pub(super) crown: [f64; 3],
}

const fn sort(kind: TreeKind, share: f64, height: [f64; 3], crown: [f64; 3]) -> Sort {
    Sort {
        kind,
        share,
        height,
        crown,
    }
}

/// The commonest along the streets of the wide map.
const SORTS: [Sort; 16] = [
    // Plane, pistache, crape myrtle and sweetgum.
    sort(Broadleaf, 13.0, [9.1, 12.2, 14.6], [6.7, 9.4, 11.9]),
    sort(Broadleaf, 8.5, [5.5, 7.3, 9.1], [4.9, 6.9, 9.1]),
    sort(Broadleaf, 7.8, [3.7, 4.6, 6.1], [2.4, 3.7, 4.6]),
    sort(Broadleaf, 4.8, [8.8, 11.6, 14.6], [5.8, 7.9, 10.1]),
    // Oaks, ash, pear, zelkova and magnolia.
    sort(Broadleaf, 4.0, [5.5, 8.5, 11.6], [4.6, 7.3, 11.0]),
    sort(Broadleaf, 3.6, [7.6, 10.4, 13.1], [6.1, 8.5, 11.0]),
    sort(Broadleaf, 3.4, [6.1, 7.6, 9.8], [3.7, 5.5, 8.2]),
    sort(Broadleaf, 2.8, [7.0, 9.8, 11.9], [6.4, 10.4, 14.6]),
    sort(Broadleaf, 2.7, [4.9, 7.6, 9.4], [4.0, 6.4, 8.8]),
    // Ginkgo, plum, camphor and elm.
    sort(Broadleaf, 2.2, [4.6, 8.5, 11.0], [2.7, 6.4, 9.1]),
    sort(Broadleaf, 2.0, [4.6, 5.5, 6.1], [2.7, 4.6, 6.1]),
    sort(Broadleaf, 1.7, [7.6, 10.4, 12.2], [6.4, 10.1, 13.1]),
    sort(Broadleaf, 1.6, [7.6, 10.4, 12.8], [7.6, 11.6, 14.0]),
    // Fan palms, Italian cypress and Canary Island pine.
    sort(Palm, 4.3, [9.1, 14.3, 20.1], [3.7, 4.3, 4.6]),
    sort(Cypress, 1.7, [4.6, 6.1, 8.8], [0.9, 1.2, 1.8]),
    sort(Conifer, 1.8, [12.2, 16.8, 19.8], [5.5, 6.4, 8.2]),
];
/// A redwood, as the list has them.
pub(super) const REDWOOD: Sort = sort(Conifer, 0.0, [12.2, 18.3, 22.9], [5.5, 6.4, 7.3]);
/// What a mapped tree is taken for when its kind is not in the list.
pub(super) const OAK: &Sort = &SORTS[4];

/// One of the list by its shares, the same for the same `key`.
pub(super) fn any(key: u64) -> &'static Sort {
    let all: f64 = SORTS.iter().map(|s| s.share).sum();
    let mut left = dice(key) * all;
    let before = SORTS.iter().take_while(|s| {
        left -= s.share;
        left >= 0.0
    });
    &SORTS[before.count().min(SORTS.len() - 1)]
}

/// A number in `[0, 1)` for a key (splitmix64).
pub(super) fn dice(key: u64) -> f64 {
    let mut z = key.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (z ^ (z >> 31)) as f64 / 2f64.powi(64)
}

/// The key of a place, kept to a quarter meter, for the roll named `salt`.
pub(super) fn key(p: DVec2, salt: u64) -> u64 {
    let q = (p * 4.0).round();
    let at = (q.x as i64 as u64) ^ (q.y as i64 as u64).rotate_left(32);
    at ^ salt.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

pub(super) fn roll(p: DVec2, salt: u64) -> f64 {
    dice(key(p, salt))
}
