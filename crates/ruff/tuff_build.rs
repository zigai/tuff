use std::{env, error::Error, io, process::Command};

fn git(args: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err(io::Error::other(String::from_utf8_lossy(&output.stderr)).into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}

pub(crate) fn identity() -> Result<(), Box<dyn Error>> {
    for name in [
        "TUFF_BUILD_VERSION",
        "TUFF_BUILD_COMMIT",
        "TUFF_BUILD_DIRTY",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let version = match env::var("TUFF_BUILD_VERSION") {
        Ok(value) => value,
        Err(_) => git(&["describe", "--tags", "--dirty", "--always"])?,
    };
    // Ruff's VS Code extension parses major.minor.patch from `--version` without a `v` prefix.
    let version = version
        .strip_prefix('v')
        .filter(|rest| rest.as_bytes().first().is_some_and(u8::is_ascii_digit))
        .unwrap_or(&version);
    let commit = match env::var("TUFF_BUILD_COMMIT") {
        Ok(value) => value,
        Err(_) => git(&["rev-parse", "--short", "HEAD"])?,
    };
    let dirty = match env::var("TUFF_BUILD_DIRTY") {
        Ok(value) => value.parse::<bool>()?,
        Err(_) => !git(&["diff", "--name-only", "HEAD"])?.is_empty(),
    };
    if let Ok(root) = git(&["rev-parse", "--show-toplevel"]) {
        for path in git(&["-C", &root, "ls-files"])?.lines() {
            println!("cargo:rerun-if-changed={root}/{path}");
        }
        for name in ["HEAD", "index", "refs", "packed-refs"] {
            println!(
                "cargo:rerun-if-changed={}",
                git(&["rev-parse", "--path-format=absolute", "--git-path", name])?
            );
        }
    }
    let suffix = if dirty { ", dirty" } else { "" };
    println!("cargo:rustc-env=TUFF_BUILD_VERSION={version}");
    println!("cargo:rustc-env=TUFF_BUILD_COMMIT={commit}");
    println!("cargo:rustc-env=TUFF_BUILD_DIRTY_SUFFIX={suffix}");
    Ok(())
}
