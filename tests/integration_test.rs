use std::fs;
use std::path::Path;

use sigmaos_hidpi_daemon_lib::{
    apply_scaling_config, compute_display_scale, validate_safe_path, DisplaySpec, HidpiError,
};

#[test]
fn compute_scale_handles_mixed_dpi_displays_and_dry_run_apply() {
    // Arrange
    let laptop_4k = DisplaySpec {
        connector: "eDP-1".into(),
        width_px: 3840,
        height_px: 2160,
        width_mm: 344,
        height_mm: 194,
    };
    let external_1080p = DisplaySpec {
        connector: "DP-1".into(),
        width_px: 1920,
        height_px: 1080,
        width_mm: 527,
        height_mm: 296,
    };
    let out = std::env::temp_dir().join("sigmaos_hidpi_monitors.conf");
    let _ = fs::remove_file(&out);

    // Act
    let s1 = compute_display_scale(&laptop_4k).expect("4k scale");
    let s2 = compute_display_scale(&external_1080p).expect("1080p scale");
    let (_, dry_cfg) = apply_scaling_config(
        &[laptop_4k.clone(), external_1080p.clone()],
        Some(&out),
        true,
    )
    .expect("dry run");
    let exists_dry = out.exists();
    let _ = apply_scaling_config(&[laptop_4k, external_1080p], Some(&out), false).expect("apply");
    let exists_apply = out.exists();
    let _ = fs::remove_file(&out);

    // Assert
    assert_eq!(s1.scale, 2.0);
    assert_eq!(s2.scale, 1.0);
    assert!(dry_cfg.contains("monitor=eDP-1,preferred,auto,2.00"));
    assert!(dry_cfg.contains("monitor=DP-1,preferred,auto,1.00"));
    assert!(!exists_dry);
    assert!(exists_apply);
}

#[test]
fn rejects_zero_dimensions_and_path_traversal() {
    // Arrange
    let bad = DisplaySpec {
        connector: "eDP-1".into(),
        width_px: 0,
        height_px: 1080,
        width_mm: 300,
        height_mm: 200,
    };

    // Act
    let dim_err = compute_display_scale(&bad).expect_err("zero width must fail");
    let trav_err =
        validate_safe_path(Path::new("../monitors.conf")).expect_err("traversal must fail");

    // Assert
    assert!(matches!(dim_err, HidpiError::Validation(_)));
    assert!(matches!(trav_err, HidpiError::UnsafePath(_)));
}
