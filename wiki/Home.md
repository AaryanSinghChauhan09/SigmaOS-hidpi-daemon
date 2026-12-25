# SigmaOS-hidpi-daemon Wiki

`SigmaOS-hidpi-daemon` is the SigmaOS Wayland/X11 per-display fractional scaling policy tool (`sigmaos-hidpi-daemon`).

## Implemented Features

- `plan`: Computes per-display DPI and scaling (`1.0`, `1.25`, `1.5`, `2.0`) and renders Wayland monitor rules (`--dry-run` default, `--apply`, `--json`).

## Verification

- `cargo fmt --check`
- `cargo clippy --offline --all-targets -- -D warnings`
- `cargo test --offline` (`2/2` AAA integration tests passing)
