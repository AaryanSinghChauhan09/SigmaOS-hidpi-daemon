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

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Depends on

- [SigmaOS-display-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-display-manager) — declared dependency
