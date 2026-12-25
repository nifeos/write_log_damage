# write_log_damage

[![check](https://github.com/nifeos/write_log_damage/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nifeos/write_log_damage/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/nifeos/write_log_damage/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/nifeos/write_log_damage/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/nifeos/write_log_damage#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/nifeos/write_log_damage/blob/main/Cargo.toml)

The damage a dying machine or a lying device does to a recorded write log: dropped writes, torn
writes, reordered writes and power cuts, applied to a disk image.

The crate is `no_std` with `alloc`, dual licensed `MIT OR Apache-2.0`, and holds no filesystem code.
A filesystem's crash test records its writes, applies this model to them, and judges each resulting
image with its own tools. The block size is one 4 KiB page. The crate samples the reordering rather
than checking every order; a caller draws one order for each seed it passes.

## Using the crate

The crate is not on crates.io. Take it from this repository:

```sh
cargo add --git https://github.com/nifeos/write_log_damage write_log_damage
```

`damaged_image` applies one `Damage`: `Cut`, `TornCut`, `Dropped` or `Torn`. It numbers the writes
from 1. For reordered writes, `intervals` splits the log at its flushes, `sampled_order` draws one
order of an interval from a seed, and `reordered_image` cuts the power after a prefix of that order.
The intervals and the orders hold indices from 0; a flush position and the `landed` of
`reordered_image` are counts of writes. A number outside its range is a mistake in the test, so
each function panics on it with a message that names the argument; the `# Panics` section of each
function says what it refuses. `cargo doc --no-deps --open` in a clone builds the
documentation of every item.

## EXAMPLES

A power cut, and a device that lost a write:

```rust
use write_log_damage::{BLOCK, Damage, Write, damaged_image};

let pristine = vec![0u8; 2 * BLOCK];
let log = [Write { block: 0, data: [1u8; BLOCK] }];

let cut = damaged_image(&pristine, &log, Damage::Cut { landed: 1 });
assert_eq!(cut[0], 1);
assert_eq!(cut[BLOCK], 0);

let dropped = damaged_image(&pristine, &log, Damage::Dropped { index: 1 });
assert_eq!(dropped[0], 0);
```

A device that reordered its writes, with the one flush after the first write:

```rust
use write_log_damage::{BLOCK, Write, intervals, reordered_image, sampled_order};

let pristine = vec![0u8; 3 * BLOCK];
let log = [1u8, 2, 3].map(|byte| Write { block: u64::from(byte) - 1, data: [byte; BLOCK] });
// The device had seen one write when the flush came.
let flushes = [1];

for interval in intervals(log.len(), &flushes) {
    for seed in 0..4 {
        let order = sampled_order(&log, interval.clone(), seed);
        for landed in 1..=order.len() {
            let image = reordered_image(&pristine, &log, &order, landed);
            // Mount `image` here. The write before the flush is always in it.
            assert_eq!(image[0], 1);
        }
    }
}
```

## What is proven

Host tests check each damage mode's exact result. They check that intervals split at each flush and
skip empty ones, and that a sampled order is a permutation keeping each block's writes in issue
order. A seed always draws the same order. A reordered cut lands its prefix on top of everything
before it. Each function refuses each argument outside its range, and the examples in this file run
as documentation tests. No model checker covers this crate. The proofs badge reports the shared
proof workflow, which finds no harness here, so the parts of the stranger test about Kani and
falsification patches do not apply.

## BUGS

- The block stays fixed at `BLOCK` bytes. A recording device that sees writes of several blocks
  splits them into one `Write` per block, which is what lets a cut or a reorder separate them.
- The crate draws sampled orders rather than every order: an interval of `n` writes has up to `n!`
  orders, and `sampled_order` draws one for each seed.
- No public name is final: every name in this crate is provisional, and can still change.

## Building and testing

The build needs a Rust toolchain, which [rustup](https://rustup.rs) installs, and the tests need a C
linker; on Ubuntu the package `build-essential` provides one.

```sh
cargo build
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

A passing `cargo test` ends with the documentation tests, which are the examples in this file.

## Minimum Rust version

Rust 1.88. To check the floor:

```sh
rustup toolchain install 1.88
cargo +1.88 build
cargo +1.88 test
```

## License

Dual licensed under `MIT OR Apache-2.0`; see `LICENSE-MIT` and `LICENSE-APACHE`.
