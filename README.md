# write_log_damage

[![check](https://github.com/nifeos/write_log_damage/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/nifeos/write_log_damage/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/nifeos/write_log_damage/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/nifeos/write_log_damage/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/nifeos/write_log_damage#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/nifeos/write_log_damage/blob/main/Cargo.toml)

The damage a dying machine or a lying device does to a recorded write log: dropped writes, torn
writes, reordered writes and power cuts, applied to a disk image.

The crate is `no_std` with `alloc`, dual licensed `MIT OR Apache-2.0`, and holds no filesystem
code. A filesystem's crash test records its writes, applies this model to them, and judges each
resulting image with its own tools. The block size is one 4 KiB page. The crate samples the
reordering rather than checking every order; a caller states how many orders it draws.

## EXAMPLES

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

## What is proven

Host tests check each damage mode's exact result. They check that intervals split at each flush and
skip empty ones, and that a sampled order is a permutation keeping each block's writes in issue
order. A seed always draws the same order. A reordered cut lands its prefix on top of everything
before it. No model checker covers this crate, and the README claims none.

## BUGS

- The block stays fixed at `BLOCK` bytes. A recording device that sees writes of several blocks
  splits them into one `Write` per block, which is what lets a cut or a reorder separate them.
- The crate draws sampled orders rather than every order: an interval of `n` writes has up to `n!`
  orders, and a caller states how many it draws.

## Building and testing

```sh
cargo build
cargo test
```

## License

Dual licensed under `MIT OR Apache-2.0`; see `LICENSE-MIT` and `LICENSE-APACHE`.
