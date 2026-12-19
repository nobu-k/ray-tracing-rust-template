//! PROVIDED — random numbers (book §8.1).
//!
//! A small generator (SplitMix64), so that the template needs no dependencies.
//! Like C++'s `std::rand`, it produces the same sequence on every run, which makes
//! a bad pixel reproducible. It is fine for rendering, but not for cryptography.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_SEED: AtomicU64 = AtomicU64::new(1);

thread_local! {
    // Every thread gets its own sequence, in case you parallelize the renderer.
    static STATE: Cell<u64> = Cell::new(mix(NEXT_SEED.fetch_add(1, Ordering::Relaxed)));
}

/// Scrambles the bits of `z`.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A random number, uniform in `[0, 1)`. The book calls this `random_double()`.
pub fn random_f64() -> f64 {
    let bits = STATE.with(|state| {
        let next = state.get().wrapping_add(0x9e37_79b9_7f4a_7c15);
        state.set(next);
        mix(next)
    });
    // An f64 holds 53 significant bits, so keep the top 53 and divide by 2^53.
    (bits >> 11) as f64 / (1_u64 << 53) as f64
}

/// A random number, uniform in `[min, max)`.
pub fn random_f64_range(min: f64, max: f64) -> f64 {
    min + (max - min) * random_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_fill_the_range_evenly() {
        const N: usize = 100_000;
        let mut buckets = [0_usize; 10];
        for _ in 0..N {
            let x = random_f64_range(-5.0, 5.0);
            assert!((-5.0..5.0).contains(&x));
            buckets[(x + 5.0) as usize] += 1;
        }
        for count in buckets {
            assert!(count.abs_diff(N / 10) < 600, "uneven buckets: {buckets:?}");
        }
    }
}
