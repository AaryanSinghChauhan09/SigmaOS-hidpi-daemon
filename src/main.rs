#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! SigmaOS Wayland/X11 per-display fractional scaling CLI (`sigmaos-hidpi-daemon`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_hidpi_daemon_lib::{apply_scaling_config, DisplaySpec, HidpiError};

fn print_usage() {
    println!(
        "sigmaos-hidpi-daemon — SigmaOS per-display HiDPI scaling policy tool\n\
         \n\
         USAGE:\n\
         \tsigmaos-hidpi-daemon [--json] [--dry-run|--apply] plan --display <name:wxh:mmx_mm> [--out <path>]\n\
         \t--help"
    );
}

fn json_escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let mut i = 0;
    while i + 1 < args.len() {
        if args[i] == flag {
            return Some(args[i + 1].clone());
        }
        i += 1;
    }
    None
}

fn parse_display(raw: &str) -> Result<DisplaySpec, HidpiError> {
    let parts: Vec<&str> = raw.split(':').collect();
    if parts.len() != 3 {
        return Err(HidpiError::Validation(format!(
            "display '{raw}' must match <connector>:<WxH>:<WmmxHmm>"
        )));
    }
    let (w_px, h_px) = parts[1]
        .split_once('x')
        .ok_or_else(|| HidpiError::Validation("invalid WxH pixel dimensions".into()))?;
    let (w_mm, h_mm) = parts[2]
        .split_once('x')
        .ok_or_else(|| HidpiError::Validation("invalid WmmxHmm dimensions".into()))?;

    Ok(DisplaySpec {
        connector: parts[0].to_string(),
        width_px: w_px
            .parse::<u32>()
            .map_err(|_| HidpiError::Validation("invalid width_px".into()))?,
        height_px: h_px
            .parse::<u32>()
            .map_err(|_| HidpiError::Validation("invalid height_px".into()))?,
        width_mm: w_mm
            .parse::<u32>()
            .map_err(|_| HidpiError::Validation("invalid width_mm".into()))?,
        height_mm: h_mm
            .parse::<u32>()
            .map_err(|_| HidpiError::Validation("invalid height_mm".into()))?,
    })
}

fn run(args: &[String]) -> Result<String, HidpiError> {
    let mut json_mode = false;
    let mut dry_run = true;
    let mut pos: Vec<String> = Vec::new();

    for a in args {
        match a.as_str() {
            "--json" => json_mode = true,
            "--dry-run" => dry_run = true,
            "--apply" => dry_run = false,
            "-h" | "--help" => {
                print_usage();
                return Ok(String::new());
            }
            _ => pos.push(a.clone()),
        }
    }

    if pos.is_empty() {
        print_usage();
        return Ok(String::new());
    }

    let cmd = pos[0].as_str();
    let rest = &pos[1..];

    match cmd {
        "plan" => {
            let disp_raw = flag_value(rest, "--display")
                .ok_or_else(|| HidpiError::Validation("missing --display".into()))?;
            let out = flag_value(rest, "--out").map(PathBuf::from);
            let spec = parse_display(&disp_raw)?;
            let (scales, rendered) = apply_scaling_config(&[spec], out.as_deref(), dry_run)?;
            if json_mode {
                Ok(format!(
                    "{{\"status\":\"ok\",\"connector\":\"{}\",\"dpi\":{:.1},\"scale\":{:.2},\"dry_run\":{},\"config\":\"{}\"}}",
                    json_escape(&scales[0].connector),
                    scales[0].dpi,
                    scales[0].scale,
                    dry_run,
                    json_escape(&rendered)
                ))
            } else {
                Ok(rendered)
            }
        }
        other => Err(HidpiError::Validation(format!(
            "unknown subcommand '{other}'"
        ))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(out) => {
            if !out.is_empty() {
                println!("{out}");
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}
