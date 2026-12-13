# rust-labs

One crate per lab under `labs/`, all in one Cargo workspace.

| # | Lab | Run |
|---|-----|-----|
| 01 | [Memory layout](labs/01-memory-layout) | `cargo run -p memory-layout` |

## Adding a lab

```sh
cargo new labs/02-something --name something
```
Then in its `Cargo.toml` use `edition.workspace = true` and add `[lints] workspace = true`.
Shared dependencies go in the root `[workspace.dependencies]`; a lab opts in with `dep = { workspace = true }`.

## Useful commands

- `cargo test -p <lab>`: run a lab's assertions
- `cargo +nightly rustc -p <lab> -- -Zprint-type-sizes`: compiler's own layout report
- `cargo rustc -p <lab> --release -- --emit=asm`: assembly lands in `target/release/deps/*.s`
