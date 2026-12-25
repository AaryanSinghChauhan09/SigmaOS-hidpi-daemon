# SigmaOS-hidpi-daemon

SigmaOS Wayland/X11 per-display fractional scaling & mixed-DPI policy daemon (`sigmaos-hidpi-daemon`).

## Capabilities

- **Mixed-DPI Calculation & Config Generation (`plan`):** Computes per-connector DPI and scaling (`1.0`, `1.25`, `1.5`, `2.0`), emits Wayland `monitor=` rules, rejects `..` path traversal, defaults to `--dry-run`, and supports `--apply` and `--json`.

## Verification

```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
