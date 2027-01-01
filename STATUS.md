# SigmaOS-hidpi-daemon — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-25 · **License:** `GPL-3.0-or-later` · **Maturity:** `Implemented`

## 1. Current Working Status

- **Description:** SigmaOS Wayland/X11 per-display fractional scaling & mixed-DPI policy daemon
- **Category / Domain:** `system` (Init System & Service Supervision)
- **Primary Language:** `Rust` · **Source Files:** 2 (250 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes

## 2. Connections

- **Provides:** `hidpi-daemon`, `fractional-scaling`, `per-monitor-dpi`
- **Depends On:** `SigmaOS-display-manager`

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-hidpi-daemon-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** Devuan init-freedom, systemd unit/socket activation, OpenRC dependency graphs, runit/s6 lightweight supervision, FreeBSD rc.d.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Add live DRM/Wayland output hotplug listener
- **Test evidence:** cargo test --offline (2 AAA integration tests: mixed-DPI 4K+1080p scale calculation & dry-run/apply output, zero-dimension & traversal guards)
- Declared next milestone: Add live DRM/Wayland output hotplug listener
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
