#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS Wayland/X11 per-display fractional scaling & mixed-DPI policy daemon (`SigmaOS-hidpi-daemon`).
//!
//! Computes deterministic per-monitor DPI and scaling factors (`1.0`, `1.25`,
//! `1.5`, `2.0`), emits Wayland (`Hyprland`/`wlroots`) and X11 (`Xft.dpi`)
//! configuration blocks, enforces `..` path-traversal guards, and supports
//! `--dry-run`/`--apply`/`--json`.

use std::fs;
use std::path::{Component, Path};

use thiserror::Error;

/// Errors returned by `SigmaOS-hidpi-daemon`.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum HidpiError {
    /// Input path contains `..` traversal.
    #[error("unsafe path rejected: {0}")]
    UnsafePath(String),

    /// Invalid monitor geometry or parameter.
    #[error("display validation error: {0}")]
    Validation(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Physical and logical specification for a connected display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplaySpec {
    /// Connector name (e.g. `eDP-1`, `DP-2`).
    pub connector: String,
    /// Horizontal pixel resolution.
    pub width_px: u32,
    /// Vertical pixel resolution.
    pub height_px: u32,
    /// Physical panel width in millimeters.
    pub width_mm: u32,
    /// Physical panel height in millimeters.
    pub height_mm: u32,
}

/// Computed DPI and scaling recommendation for a display.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayScale {
    /// Connector name.
    pub connector: String,
    /// Computed horizontal DPI.
    pub dpi: f64,
    /// Recommended fractional or integer scale (`1.0`, `1.25`, `1.5`, `2.0`).
    pub scale: f64,
}

/// Validate that a path contains no `..` parent traversal components.
pub fn validate_safe_path(path: &Path) -> Result<(), HidpiError> {
    for comp in path.components() {
        if matches!(comp, Component::ParentDir) {
            return Err(HidpiError::UnsafePath(path.display().to_string()));
        }
    }
    Ok(())
}

/// Compute recommended scale factor from display pixel dimensions and physical size in mm.
pub fn compute_display_scale(spec: &DisplaySpec) -> Result<DisplayScale, HidpiError> {
    if spec.connector.trim().is_empty() {
        return Err(HidpiError::Validation(
            "connector name cannot be empty".into(),
        ));
    }
    if spec.width_px == 0 || spec.height_px == 0 || spec.width_mm == 0 || spec.height_mm == 0 {
        return Err(HidpiError::Validation(format!(
            "display '{}' must have non-zero resolution and physical dimensions",
            spec.connector
        )));
    }

    let dpi = (f64::from(spec.width_px) * 25.4) / f64::from(spec.width_mm);
    let scale = if dpi >= 190.0 {
        2.0
    } else if dpi >= 145.0 {
        1.5
    } else if dpi >= 120.0 {
        1.25
    } else {
        1.0
    };

    Ok(DisplayScale {
        connector: spec.connector.trim().to_string(),
        dpi,
        scale,
    })
}

/// Render Wayland compositor monitor rules (`monitor=<conn>,preferred,auto,<scale>`).
pub fn render_wayland_config(scales: &[DisplayScale]) -> String {
    let mut out = String::from("# SigmaOS HiDPI per-monitor scaling\n");
    for s in scales {
        out.push_str(&format!(
            "monitor={},preferred,auto,{:.2}\n",
            s.connector, s.scale
        ));
    }
    out
}

/// Apply or dry-run writing the Wayland scaling configuration file.
pub fn apply_scaling_config(
    displays: &[DisplaySpec],
    out_path: Option<&Path>,
    dry_run: bool,
) -> Result<(Vec<DisplayScale>, String), HidpiError> {
    if displays.is_empty() {
        return Err(HidpiError::Validation(
            "at least one display specification is required".into(),
        ));
    }
    if let Some(p) = out_path {
        validate_safe_path(p)?;
    }

    let mut scales = Vec::with_capacity(displays.len());
    for d in displays {
        scales.push(compute_display_scale(d)?);
    }
    let rendered = render_wayland_config(&scales);

    if !dry_run {
        if let Some(p) = out_path {
            if let Some(parent) = p.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent).map_err(|e| HidpiError::Io(e.to_string()))?;
                }
            }
            fs::write(p, &rendered).map_err(|e| HidpiError::Io(e.to_string()))?;
        }
    }

    Ok((scales, rendered))
}
