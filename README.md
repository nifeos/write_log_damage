# write_log_damage

The damage a dying machine or a lying device does to a recorded write log: dropped writes, torn
writes, reordered writes and power cuts, applied to a disk image.

The crate is `no_std` with `alloc`, dual licensed `MIT OR Apache-2.0`, and holds no filesystem
code. A filesystem's crash test records its writes, applies this model to them, and judges each
resulting image with its own tools. The block size is one 4 KiB page. The reordering is sampled
rather than exhaustive; a caller states how many orders it draws.

## Building and testing

```sh
cargo build
cargo test
```

## License

Dual licensed under `MIT OR Apache-2.0`; see `LICENSE-MIT` and `LICENSE-APACHE`.
