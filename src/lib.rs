//! **The damage a dying machine or a lying device does to a disk, applied to a recorded write
//! log**. The `RedoxFS` crash consistency work made it for `RedoxFS`, and the ext4 crash sweeps
//! through `rsext4` under the crash injector apply it to ext4.
//!
//! A workload runs once against a recording device, whose ordered log of block writes and flushes
//! is exactly what the platter was asked to do. Each crash is then the pristine image plus a prefix,
//! a mutilation or a reordering of that log. For a device that persists writes in issue order that
//! is the crash itself, not an approximation, and every fault point starts from a byte-identical
//! image. The recording device and the mount that judges the result belong to the filesystem under
//! test; this crate holds only the part that knows nothing about any filesystem.

//! # Reordering, and what a flush promises
//!
//! A device with a volatile write cache may persist the writes it acknowledged in any order until
//! the next flush, which returns only once every earlier write is on the platter. So a cut inside
//! the interval between two flushes leaves every write before the interval whole and some subset of
//! the interval's writes. [`sampled_order`] draws one order a device could have used, and
//! [`reordered_image`] cuts after a prefix of it. Two writes to one block keep their issue order in
//! every sampled order: a later write to a block a device has acknowledged replaces the earlier one
//! in its cache, and no device persists the older bytes over the newer.

//! # BUGS
//!
//! - The block is fixed at [`BLOCK`] bytes. A recording device that sees writes of several blocks
//!   splits them into one [`Write`] per block, which is what lets a cut or a reorder separate them.
//! - The reordering is sampled, not exhaustive: an interval of `n` writes has up to `n!` orders,
//!   and [`sampled_order`] draws one for each seed.
//!
//! Name: provisional, minted 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps, when the model
//! left `redoxfs_server::crash` so an independent implementation could link it without `RedoxFS`. calef names crates.

#![no_std]

// The README's examples are doctests, so a reader can run every one of them.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExample;

extern crate alloc;

use alloc::vec::Vec;
use core::ops::Range;

/// The size of one recorded block write, in bytes.
///
/// Name: provisional, minted by the `RedoxFS` crash consistency work in
/// `redoxfs_server::crash`, moved here 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
pub const BLOCK: usize = 4096;

/// One block write, as the device saw it: which block, and the [`BLOCK`] bytes offered for it.
///
/// Name: provisional, minted by the `RedoxFS` crash consistency work in
/// `redoxfs_server::crash`, moved here 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
pub struct Write {
    /// The block written, in units of [`BLOCK`] bytes from the start of the device.
    pub block: u64,
    /// The bytes the device was given for it.
    pub data: [u8; BLOCK],
}

/// What went wrong at the device. Every variant is stated in terms of **what reached the platter**,
/// because that is the only thing a filesystem can reason about; whether the write returned success
/// to the caller is a separate question, and it is what makes [`Damage::Dropped`] interesting.
///
/// Name: provisional, minted by the `RedoxFS` crash consistency work in
/// `redoxfs_server::crash`, moved here 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
#[derive(Clone, Copy, Debug)]
pub enum Damage {
    /// A power cut. Writes `1..=landed` reached the platter; nothing after did, and the process is
    /// gone with them.
    Cut {
        /// How many writes landed, from 0 to the length of the log.
        landed: usize,
    },
    /// A power cut that caught a write in flight: writes `1..landed` are whole, write `landed`
    /// landed only its first `bytes` bytes, and the rest of that block still holds the old
    /// contents. Nothing after landed.
    TornCut {
        /// The write the cut caught, numbered from 1.
        landed: usize,
        /// How many of its leading bytes landed, at most [`BLOCK`].
        bytes: usize,
    },
    /// A device that **acknowledged write `index` and never persisted it**, then carried on
    /// persisting everything after. A volatile write cache that lost one block, or a disk that
    /// lies about ordering.
    Dropped {
        /// The write that never landed, numbered from 1.
        index: usize,
    },
    /// The same lie with a half-written block: write `index` persisted only its first `bytes`
    /// bytes, and every write after it landed whole.
    Torn {
        /// The write that landed torn, numbered from 1.
        index: usize,
        /// How many of its leading bytes landed, at most [`BLOCK`].
        bytes: usize,
    },
}

/// Refuses a log that holds a write to a block not wholly inside `image`.
fn check_writes(image: &[u8], log: &[Write]) {
    let blocks = image.len() / BLOCK;
    for (i, write) in log.iter().enumerate() {
        assert!(
            write.block < blocks as u64,
            "write {} of `log` is to block {}, and `pristine` holds {blocks} whole blocks",
            i + 1,
            write.block,
        );
    }
}

fn apply(image: &mut [u8], write: &Write, bytes: usize) {
    let offset = write.block as usize * BLOCK;
    image[offset..offset + bytes].copy_from_slice(&write.data[..bytes]);
}

/// Rebuild the image the platter would hold after `damage`, from the pristine image and the log.
///
/// Writes are numbered from 1 in issue order, matching how a person counts them when reading a
/// trace. The pristine image is never modified.
///
/// # Panics
///
/// When `damage` names a write that `log` does not hold, when its `bytes` is more than [`BLOCK`],
/// or when any write of `log` is to a block not wholly inside `pristine`.
///
/// Name: provisional, minted by the `RedoxFS` crash consistency work in
/// `redoxfs_server::crash`, moved here 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
pub fn damaged_image(pristine: &[u8], log: &[Write], damage: Damage) -> Vec<u8> {
    check_writes(pristine, log);
    let mut image = pristine.to_vec();
    match damage {
        Damage::Cut { landed } => {
            assert!(
                landed <= log.len(),
                "`landed` is {landed}, and `log` holds {} writes",
                log.len()
            );
            for write in &log[..landed] {
                apply(&mut image, write, BLOCK);
            }
        }
        Damage::TornCut { landed, bytes } => {
            assert!(
                (1..=log.len()).contains(&landed),
                "`landed` is {landed}, outside the {} writes of `log`, numbered from 1",
                log.len()
            );
            assert!(
                bytes <= BLOCK,
                "`bytes` is {bytes}, more than the {BLOCK} of a block"
            );
            for write in &log[..landed - 1] {
                apply(&mut image, write, BLOCK);
            }
            apply(&mut image, &log[landed - 1], bytes);
        }
        Damage::Dropped { index } => {
            assert!(
                (1..=log.len()).contains(&index),
                "`index` is {index}, outside the {} writes of `log`, numbered from 1",
                log.len()
            );
            for (i, write) in log.iter().enumerate() {
                if i + 1 != index {
                    apply(&mut image, write, BLOCK);
                }
            }
        }
        Damage::Torn { index, bytes } => {
            assert!(
                (1..=log.len()).contains(&index),
                "`index` is {index}, outside the {} writes of `log`, numbered from 1",
                log.len()
            );
            assert!(
                bytes <= BLOCK,
                "`bytes` is {bytes}, more than the {BLOCK} of a block"
            );
            for (i, write) in log.iter().enumerate() {
                apply(
                    &mut image,
                    write,
                    if i + 1 == index { bytes } else { BLOCK },
                );
            }
        }
    }
    image
}

/// The intervals between flushes, as ranges of 0-based indices into a log of `writes` writes.
///
/// `flushes` holds, for each flush the device saw, how many writes it had seen before it, in
/// order. An interval holds the writes between two flushes; one with no writes is left out, and the
/// writes after the last flush form the last interval.
///
/// # Panics
///
/// When `flushes` is out of order or holds a position past `writes`.
///
/// Name: provisional, minted 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
pub fn intervals(writes: usize, flushes: &[usize]) -> Vec<Range<usize>> {
    let mut out = Vec::new();
    let mut start = 0;
    for &end in flushes.iter().chain(core::iter::once(&writes)) {
        assert!(
            end >= start,
            "`flushes` is out of order: {end} comes after {start}"
        );
        assert!(
            end <= writes,
            "`flushes` holds {end}, and the log holds {writes} writes"
        );
        if end > start {
            out.push(start..end);
            start = end;
        }
    }
    out
}

/// One order in which a device could have persisted the writes of `interval`, drawn from `seed`:
/// a permutation of the interval's indices in which the writes to any one block keep their issue
/// order. The same seed draws the same order.
///
/// # Panics
///
/// When `interval` ends before it starts or past the end of `log`.
///
/// Name: provisional, minted 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
pub fn sampled_order(log: &[Write], interval: Range<usize>, seed: u64) -> Vec<usize> {
    assert!(
        interval.start <= interval.end && interval.end <= log.len(),
        "`interval` is {interval:?}, outside the {} writes of `log`",
        log.len()
    );
    let mut order: Vec<usize> = interval.collect();
    // A Fisher-Yates shuffle driven by xorshift64, so the crate needs no random-number dependency.
    let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
    for i in (1..order.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        order.swap(i, (state % (i as u64 + 1)) as usize);
    }
    // Put each block's writes back in issue order, in the slots the shuffle gave that block.
    let mut slots: Vec<(u64, usize)> = order
        .iter()
        .enumerate()
        .map(|(slot, &index)| (log[index].block, slot))
        .collect();
    slots.sort_unstable();
    let mut by_block: Vec<(u64, usize)> = order.iter().map(|&i| (log[i].block, i)).collect();
    by_block.sort_unstable();
    for ((_, slot), (_, index)) in slots.into_iter().zip(by_block) {
        order[slot] = index;
    }
    order
}

/// Rebuild the image the platter would hold after a cut inside a reordered interval: every write
/// before `order`'s interval whole, then the first `landed` writes of `order`, and nothing after.
///
/// `order` is a permutation of one interval's indices, as [`sampled_order`] draws one.
///
/// # Panics
///
/// When `order` is empty, holds an index past `log`, or is not a permutation of one interval's
/// indices; when `landed` is more than the length of `order`; or when any write of `log` is to a
/// block not wholly inside `pristine`.
///
/// Name: provisional, minted 2026-11-28 (UTC) by milestone/997-ext4-crash-sweeps.
pub fn reordered_image(pristine: &[u8], log: &[Write], order: &[usize], landed: usize) -> Vec<u8> {
    check_writes(pristine, log);
    let mut indices = order.to_vec();
    indices.sort_unstable();
    let (Some(&start), Some(&last)) = (indices.first(), indices.last()) else {
        panic!("`order` is empty, so it names no interval");
    };
    assert!(
        last < log.len(),
        "`order` holds index {last}, and `log` holds {} writes",
        log.len()
    );
    assert!(
        indices.windows(2).all(|pair| pair[0] + 1 == pair[1]),
        "`order` is not a permutation of one interval: {order:?}",
    );
    assert!(
        landed <= order.len(),
        "`landed` is {landed}, and `order` holds {} writes",
        order.len()
    );
    let mut image = pristine.to_vec();
    for write in &log[..start] {
        apply(&mut image, write, BLOCK);
    }
    for &index in &order[..landed] {
        apply(&mut image, &log[index], BLOCK);
    }
    image
}

#[cfg(test)]
mod tests {
    extern crate std;

    use alloc::string::{String, ToString};
    use alloc::vec;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use super::*;

    fn write(block: u64, byte: u8) -> Write {
        Write {
            block,
            data: [byte; BLOCK],
        }
    }

    fn blocks(image: &[u8]) -> Vec<u8> {
        image.chunks(BLOCK).map(|b| b[0]).collect()
    }

    #[test]
    fn each_damage_lands_what_it_says() {
        let pristine = vec![0u8; 3 * BLOCK];
        let log = [write(0, 1), write(1, 2), write(2, 3)];
        let at = |damage| blocks(&damaged_image(&pristine, &log, damage));
        assert_eq!(at(Damage::Cut { landed: 2 }), [1, 2, 0]);
        assert_eq!(at(Damage::Dropped { index: 2 }), [1, 0, 3]);
        let torn = damaged_image(
            &pristine,
            &log,
            Damage::TornCut {
                landed: 2,
                bytes: 8,
            },
        );
        assert_eq!(
            (torn[BLOCK + 7], torn[BLOCK + 8], torn[2 * BLOCK]),
            (2, 0, 0)
        );
        let lied = damaged_image(&pristine, &log, Damage::Torn { index: 1, bytes: 8 });
        assert_eq!((lied[7], lied[8], lied[2 * BLOCK]), (1, 0, 3));
    }

    #[test]
    fn intervals_split_at_each_flush_and_skip_empty_ones() {
        assert_eq!(intervals(5, &[2, 2, 5]), vec![0..2, 2..5]);
        assert_eq!(intervals(5, &[]), vec![0..5]);
        assert_eq!(intervals(4, &[1]), vec![0..1, 1..4]);
    }

    #[test]
    fn a_sampled_order_is_a_permutation_keeping_each_block_in_issue_order() {
        let log = [
            write(0, 1),
            write(7, 2),
            write(3, 3),
            write(7, 4),
            write(5, 5),
            write(3, 6),
            write(7, 7),
        ];
        let mut moved = false;
        for seed in 0..64 {
            let order = sampled_order(&log, 1..7, seed);
            let mut sorted = order.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (1..7).collect::<Vec<_>>());
            for block in [3, 7] {
                let issued: Vec<usize> = order
                    .iter()
                    .copied()
                    .filter(|&i| log[i].block == block)
                    .collect();
                assert!(
                    issued.windows(2).all(|w| w[0] < w[1]),
                    "seed {seed}: {order:?}"
                );
            }
            assert_eq!(order, sampled_order(&log, 1..7, seed));
            moved |= order != (1..7).collect::<Vec<_>>();
        }
        assert!(moved, "no seed reordered anything");
    }

    /// The crash sweeps' expected output depends on the exact orders a seed draws, so a change to
    /// the generator shows here first rather than as a changed count.
    #[test]
    fn a_seed_always_draws_the_same_order() {
        let log: Vec<Write> = (0..8).map(|b| write(b, 0)).collect();
        assert_eq!(sampled_order(&log, 0..8, 1), [2, 1, 3, 6, 7, 0, 4, 5]);
        assert_eq!(sampled_order(&log, 0..8, 2), [4, 7, 5, 1, 0, 6, 2, 3]);
    }

    #[test]
    fn a_reordered_cut_lands_the_interval_prefix_on_top_of_everything_before_it() {
        let pristine = vec![0u8; 4 * BLOCK];
        let log = [write(0, 1), write(1, 2), write(2, 3), write(3, 4)];
        let image = reordered_image(&pristine, &log, &[3, 1, 2], 1);
        assert_eq!(blocks(&image), [1, 0, 0, 4]);
        let whole = reordered_image(&pristine, &log, &[3, 1, 2], 3);
        assert_eq!(
            blocks(&whole),
            blocks(&damaged_image(&pristine, &log, Damage::Cut { landed: 4 }))
        );
    }

    /// The message of the panic that refuses `call`.
    fn refusal<T>(call: impl FnOnce() -> T) -> String {
        let Err(payload) = catch_unwind(AssertUnwindSafe(call)) else {
            panic!("the call was not refused");
        };
        match payload.downcast::<String>() {
            Ok(message) => *message,
            Err(payload) => payload
                .downcast_ref::<&str>()
                .expect("a panic message")
                .to_string(),
        }
    }

    #[test]
    fn a_damage_outside_the_log_is_refused() {
        let pristine = vec![0u8; 2 * BLOCK];
        let log = [write(0, 1), write(1, 2)];
        let why = |damage| refusal(|| damaged_image(&pristine, &log, damage));
        assert_eq!(
            why(Damage::Cut { landed: 3 }),
            "`landed` is 3, and `log` holds 2 writes"
        );
        for landed in [0, 3] {
            assert_eq!(
                why(Damage::TornCut { landed, bytes: 8 }),
                std::format!(
                    "`landed` is {landed}, outside the 2 writes of `log`, numbered from 1"
                )
            );
        }
        for index in [0, 3] {
            let expected =
                std::format!("`index` is {index}, outside the 2 writes of `log`, numbered from 1");
            assert_eq!(why(Damage::Dropped { index }), expected);
            assert_eq!(why(Damage::Torn { index, bytes: 8 }), expected);
        }
        assert_eq!(
            refusal(|| damaged_image(&pristine, &[], Damage::Dropped { index: 1 })),
            "`index` is 1, outside the 0 writes of `log`, numbered from 1"
        );
    }

    #[test]
    fn a_tear_of_more_than_a_block_is_refused() {
        let pristine = vec![0u8; BLOCK];
        let log = [write(0, 1)];
        let at = |damage| damaged_image(&pristine, &log, damage);
        let bytes = BLOCK + 1;
        let expected = "`bytes` is 4097, more than the 4096 of a block";
        assert_eq!(
            refusal(|| at(Damage::TornCut { landed: 1, bytes })),
            expected
        );
        assert_eq!(refusal(|| at(Damage::Torn { index: 1, bytes })), expected);
        for (bytes, byte) in [(0, 0), (BLOCK, 1)] {
            let landed = vec![byte; BLOCK];
            assert_eq!(at(Damage::TornCut { landed: 1, bytes }), landed);
            assert_eq!(at(Damage::Torn { index: 1, bytes }), landed);
        }
    }

    #[test]
    fn a_write_outside_the_image_is_refused_wherever_the_cut_falls() {
        let pristine = vec![0u8; 3 * BLOCK];
        for block in [3, 1 << 52] {
            let log = [write(block, 1)];
            let expected = std::format!(
                "write 1 of `log` is to block {block}, and `pristine` holds 3 whole blocks"
            );
            assert_eq!(
                refusal(|| damaged_image(&pristine, &log, Damage::Cut { landed: 0 })),
                expected
            );
            assert_eq!(
                refusal(|| reordered_image(&pristine, &log, &[0], 0)),
                expected
            );
        }
        let partial = vec![0u8; 2 * BLOCK + 1];
        let log = [write(2, 1)];
        let expected = "write 1 of `log` is to block 2, and `pristine` holds 2 whole blocks";
        assert_eq!(
            refusal(|| damaged_image(&partial, &log, Damage::Cut { landed: 0 })),
            expected
        );
        assert_eq!(
            refusal(|| reordered_image(&partial, &log, &[0], 0)),
            expected
        );
        let image = damaged_image(&pristine, &log, Damage::Cut { landed: 1 });
        assert_eq!(blocks(&image), [0, 0, 1]);
    }

    #[test]
    fn flushes_out_of_order_or_past_the_log_are_refused() {
        assert_eq!(
            refusal(|| intervals(3, &[5])),
            "`flushes` holds 5, and the log holds 3 writes"
        );
        assert_eq!(
            refusal(|| intervals(5, &[4, 2])),
            "`flushes` is out of order: 2 comes after 4"
        );
        assert!(intervals(0, &[0]).is_empty());
    }

    #[test]
    fn an_interval_outside_the_log_is_refused() {
        let log = [write(0, 1), write(1, 2), write(2, 3)];
        for interval in [1..4, Range { start: 2, end: 1 }] {
            let expected =
                std::format!("`interval` is {interval:?}, outside the 3 writes of `log`");
            assert_eq!(refusal(|| sampled_order(&log, interval, 0)), expected);
        }
        assert!(sampled_order(&log, 3..3, 0).is_empty());
    }

    #[test]
    fn an_order_that_is_not_one_interval_is_refused() {
        let pristine = vec![0u8; 3 * BLOCK];
        let log = [write(0, 1), write(1, 2), write(2, 3)];
        let why =
            |order: &[usize], landed| refusal(|| reordered_image(&pristine, &log, order, landed));
        assert_eq!(why(&[], 0), "`order` is empty, so it names no interval");
        assert_eq!(
            why(&[3], 0),
            "`order` holds index 3, and `log` holds 3 writes"
        );
        for order in [[2, 0], [1, 1]] {
            assert!(why(&order, 0).starts_with("`order` is not a permutation of one interval: "));
        }
        assert_eq!(why(&[2, 1], 3), "`landed` is 3, and `order` holds 2 writes");
        let image = reordered_image(&pristine, &log, &[2, 1], 0);
        assert_eq!(blocks(&image), [1, 0, 0]);
    }
}
