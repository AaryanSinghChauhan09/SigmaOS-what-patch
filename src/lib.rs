//! what-patch-compatible Debian patch-system detector — a faithful
//! port of the devscripts shell script.

use std::env;
use std::fs;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn usage(prog: &str) -> String {
    format!(
        "Usage: {prog} [-v]\n\nRun this inside the source directory of a Debian package and it will detect\nthe patch system that it uses.\n\n -v: Enable verbose mode:\n     - Print a list of all those files outside the debian/ directory that have\n       been modified (if any).\n     - Report additional details about patch systems, if available.\n"
    )
}

fn is_readable(path: &Path) -> bool {
    // `test -r` semantics: readable file or directory.
    fs::File::open(path).is_ok() || path.is_dir()
}

/// `grep -F pat file | grep -q -v "^#"` — some line contains `pat`
/// (fixed string, byte-oriented like grep) and does not start with '#'.
fn pattern_hit(text: &[u8], pat: &str) -> bool {
    let needle = pat.as_bytes();
    text.split(|&b| b == b'\n')
        .any(|l| contains_subslice(l, needle) && !l.starts_with(b"#"))
}

fn contains_subslice(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `grep: FILE: ERRMSG` — strip the " (os error N)" suffix.
fn grep_error(path: &str, e: &io::Error) -> String {
    let msg = e.to_string();
    let msg = msg.split(" (os error").next().unwrap_or(&msg);
    format!("grep: {}: {}", path, msg)
}

/// `grep ^include debian/rules | grep -vF '$(' | awk '{print $2}'`
/// Byte-oriented like the reference pipeline.
fn include_files(rules: &[u8]) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for line in rules.split(|&b| b == b'\n') {
        if !line.starts_with(b"include") {
            continue;
        }
        if line.windows(2).any(|w| w == b"$(") {
            continue;
        }
        // awk '{print $2}' — second whitespace-separated field.
        let fields: Vec<&[u8]> = line
            .split(|b| b" \t\n\x0b\x0c\r".contains(b))
            .filter(|f| !f.is_empty())
            .collect();
        if let Some(f) = fields.get(1) {
            out.push(f.to_vec());
        }
    }
    out
}

fn run_cmd(cmd: &str, args: &[&str]) -> String {
    // stderr is inherited (the reference lets command-substitution
    // errors reach the terminal).
    Command::new(cmd)
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim_end().to_string())
        .unwrap_or_default()
}

/// Run what-patch; returns process exit code. `prog` is argv[0] verbatim
/// (the reference prints `$0`, not the basename).
pub fn run(args: &[String], prog: &str) -> i32 {
    let first = args.first().map(|s| s.as_str()).unwrap_or("");
    if first == "-h" || first == "--help" {
        print!("{}", usage(prog));
        return 0;
    }
    let verbose = first == "-v";

    // Walk up until debian/rules is readable.
    let mut dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        if is_readable(&dir.join("debian/rules")) {
            break;
        }
        if dir == Path::new("/") {
            let _ = writeln!(io::stdout(), "Can't find debian/rules.");
            return 1;
        }
        if !dir.pop() {
            let _ = writeln!(io::stdout(), "Can't find debian/rules.");
            return 1;
        }
    }
    // The reference `cd`s into the found directory; operate there.
    let rules_path = dir.join("debian/rules");
    let rules = fs::read(&rules_path).unwrap_or_default();

    if verbose {
        // lsdiff -z ../<source>_<version>.diff.gz | grep -v 'debian/'
        let src = run_cmd("dpkg-parsechangelog", &["-SSource"]);
        let ver = run_cmd("dpkg-parsechangelog", &["-SVersion"]);
        let diffgz = format!("../{}_{}.diff.gz", src, ver);
        let lsdiff = Command::new("lsdiff")
            .arg("-z")
            .arg(&diffgz)
            .current_dir(&dir)
            .stderr(Stdio::null())
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default();
        let files: Vec<&str> = lsdiff.lines().filter(|l| !l.contains("debian/")).collect();
        if !files.is_empty() {
            let _ = writeln!(
                io::stdout(),
                "Following files were modified outside of the debian/ directory:"
            );
            for f in &files {
                let _ = writeln!(io::stdout(), "{}", f);
            }
            let _ = writeln!(io::stdout(), "--------------------");
            let _ = writeln!(io::stdout());
            let _ = write!(io::stdout(), "Patch System: ");
            let _ = io::stdout().flush();
        }
    }

    // quilt check on debian/source/format.
    let format_path = dir.join("debian/source/format");
    if let Ok(fmt) = fs::read(&format_path) {
        if contains_subslice(&fmt, b"quilt") {
            println!("quilt");
            return 0;
        }
    }

    // Candidate files: debian/rules then its include files (word-split
    // on IFS whitespace, like the shell `for filename in $(...)`).
    let mut candidates: Vec<Vec<u8>> = vec![b"debian/rules".to_vec()];
    for inc in include_files(&rules) {
        for w in inc.split(|b| b" \t\n\x0b\x0c\r".contains(b)) {
            if !w.is_empty() {
                candidates.push(w.to_vec());
            }
        }
    }

    // Per file, check patterns in order; first hit wins.
    const PATTERNS: [(&str, &str, &str); 5] = [
        (
            "patchsys.mk",
            "cdbs",
            "cdbs (patchsys.mk: see 'cdbs-edit-patch')",
        ),
        ("quilt", "quilt", "quilt"),
        ("dbs-build.mk", "dbs", "dbs (see 'dbs-edit-patch')"),
        ("dpatch", "dpatch", "dpatch (see 'patch-edit-patch')"),
        ("*.diff", "diff splash", "diff splash (check debian/rules)"),
    ];
    for cand in &candidates {
        let cand_path = dir.join(std::ffi::OsStr::from_bytes(cand));
        let cand_disp = String::from_utf8_lossy(cand);
        let text = match fs::read(&cand_path) {
            Ok(t) => t,
            // Each of the 5 `grep -F` invocations reports the error.
            Err(e) => {
                for _ in 0..PATTERNS.len() {
                    let _ = writeln!(io::stderr(), "{}", grep_error(&cand_disp, &e));
                }
                continue;
            }
        };
        for (pat, plain, verb) in PATTERNS {
            if pattern_hit(&text, pat) {
                println!("{}", if verbose { verb } else { plain });
                return 0;
            }
        }
    }

    if dir.join("debian/patches").is_dir() {
        println!(
            "{}",
            if verbose {
                "unknown patch system (see debian/patches/ and debian/rules)"
            } else {
                "unknown patch system"
            }
        );
    } else {
        println!(
            "{}",
            if verbose {
                "patchless? (did not find debian/patches/)"
            } else {
                "patchless?"
            }
        );
    }
    0
}
