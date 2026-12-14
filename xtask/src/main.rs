use std::{env, path::Path, process::Command};

use anyhow::{Context, Result, ensure};

fn main() -> Result<()> {
    ensure!(
        env::args().skip(1).eq(["before-build"]),
        "Usage: cargo xtask before-build"
    );
    let platform = env::var("TAURI_ENV_PLATFORM").unwrap_or_default();
    let debug = env::var("TAURI_ENV_DEBUG").as_deref() == Ok("true");
    let status = frontend_build(&platform, debug)?
        .status()
        .context("Could not run trunk")?;
    ensure!(status.success(), "trunk build failed ({status})");
    Ok(())
}

fn frontend_build(platform: &str, debug: bool) -> Result<Command> {
    ensure!(
        !matches!(platform, "android" | "androideabi" | "ios"),
        "AltEgo 2 supports desktop builds only"
    );

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut trunk = Command::new("trunk");
    trunk.current_dir(root).arg("build");
    if !debug {
        trunk.arg("--release");
    }
    Ok(trunk)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunk_matches_the_desktop_build_profile() {
        for platform in ["linux", "windows", "darwin"] {
            let release = frontend_build(platform, false).unwrap();
            assert_eq!(release.get_program(), "trunk");
            assert!(release.get_args().eq(["build", "--release"]));

            let debug = frontend_build(platform, true).unwrap();
            assert!(debug.get_args().eq(["build"]));
        }
    }

    #[test]
    fn mobile_targets_are_rejected_before_running_trunk() {
        for platform in ["android", "androideabi", "ios"] {
            for debug in [false, true] {
                assert!(frontend_build(platform, debug).is_err());
            }
        }
    }
}
