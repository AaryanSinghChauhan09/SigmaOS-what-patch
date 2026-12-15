//! AAA integration tests for SigmaOS-what-patch.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_what-patch"))
}

fn fixture(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("what-patch-test-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("debian")).unwrap();
    dir
}

fn run(dir: &PathBuf, args: &[&str]) -> (String, i32) {
    let out = Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
    s.push_str(&String::from_utf8_lossy(&out.stderr));
    (s, out.status.code().unwrap_or(-1))
}

#[test]
fn detects_cdbs_via_patchsys_mk() {
    let d = fixture("cdbs");
    fs::write(d.join("debian/rules"), "include debian/foo.mk\n").unwrap();
    fs::write(d.join("debian/foo.mk"), "patchsys.mk\n").unwrap();
    let (out, rc) = run(&d, &[]);
    assert_eq!(out, "cdbs\n");
    assert_eq!(rc, 0);
}

#[test]
fn detects_quilt_via_source_format() {
    let d = fixture("quilt");
    fs::create_dir_all(d.join("debian/source")).unwrap();
    fs::write(d.join("debian/rules"), "#!/bin/sh\n").unwrap();
    fs::write(d.join("debian/source/format"), "3.0 (quilt)\n").unwrap();
    let (out, rc) = run(&d, &[]);
    assert_eq!(out, "quilt\n");
    assert_eq!(rc, 0);
}

#[test]
fn detects_dbs_dpatch_diff_splash() {
    for (pat, want) in [
        ("dbs-build.mk", "dbs\n"),
        ("dpatch", "dpatch\n"),
        ("*.diff", "diff splash\n"),
    ] {
        let d = fixture(&format!("det-{}", want.trim()));
        fs::write(d.join("debian/rules"), "#!/bin/sh\n").unwrap();
        fs::write(d.join("debian/rules"), format!("{}\n", pat)).unwrap();
        let (out, _) = run(&d, &[]);
        assert_eq!(out, want);
    }
}

#[test]
fn commented_pattern_does_not_match() {
    let d = fixture("comment");
    fs::write(d.join("debian/rules"), "# patchsys.mk\n").unwrap();
    let (out, _) = run(&d, &[]);
    assert_eq!(out, "patchless?\n");
}

#[test]
fn unknown_when_patches_dir_exists() {
    let d = fixture("unknown");
    fs::create_dir_all(d.join("debian/patches")).unwrap();
    fs::write(d.join("debian/rules"), "#!/bin/sh\n").unwrap();
    let (out, _) = run(&d, &[]);
    assert_eq!(out, "unknown patch system\n");
}

#[test]
fn verbose_suffixes() {
    let d = fixture("verbose");
    fs::write(d.join("debian/rules"), "dpatch\n").unwrap();
    // A changelog keeps dpkg-parsechangelog quiet in verbose mode.
    fs::write(
        d.join("debian/changelog"),
        "pkg (1.0-1) unstable; urgency=low\n\n  * init\n\n -- A U Thor <a@b.c>  Mon, 01 Jan 2024 00:00:00 +0000\n",
    )
    .unwrap();
    let (out, _) = run(&d, &["-v"]);
    assert_eq!(out, "dpatch (see 'patch-edit-patch')\n");
}

#[test]
fn walks_up_to_find_debian_rules() {
    let d = fixture("nested");
    fs::write(d.join("debian/rules"), "dbs-build.mk\n").unwrap();
    let deep = d.join("a/b/c");
    fs::create_dir_all(&deep).unwrap();
    let (out, _) = run(&deep, &[]);
    assert_eq!(out, "dbs\n");
}

#[test]
fn help_uses_argv0() {
    let d = fixture("help");
    fs::write(d.join("debian/rules"), "x\n").unwrap();
    let (out, rc) = run(&d, &["--help"]);
    assert!(out.starts_with("Usage: "));
    assert!(out.contains("[-v]"));
    assert_eq!(rc, 0);
}
