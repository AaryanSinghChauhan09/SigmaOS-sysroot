//! sigmaos-sysroot — sysroot staging tool (debootstrap/sbuild-style).
//!
//! Usage: sigmaos-sysroot --root DIR <command> [args]
//!
//! Commands:
//!   stage <src> <dest>        stage a file into the sysroot
//!   stage-dir <src> <dest>    stage a directory recursively
//!   list                      list manifest entries
//!   stats                     entry/byte totals
//!   manifest                  write MANIFEST into the sysroot
//!   verify                    check on-disk files against manifest
//!
//! Sysroot: `--root DIR` (required), default
//! `$SIGMAOS_SYSROOT` or `$XDG_STATE_HOME/sigmaos/sysroot`.

use sigmaos_sysroot::Sysroot;
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-sysroot: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-sysroot [--root DIR] <command>\n\
         \n\
         commands:\n\
         \x20 stage <src> <dest>\n\
         \x20 stage-dir <src> <dest>\n\
         \x20 list\n\
         \x20 stats\n\
         \x20 manifest\n\
         \x20 verify";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn root_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_SYSROOT")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/sysroot"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/sysroot"))
        })
        .unwrap_or_else(|| PathBuf::from("sysroot"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--root" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--root requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (root, rest) = match root_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut sys = match Sysroot::open(&root) {
        Ok(s) => s,
        Err(e) => return fail(e),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    match cmd {
        "stage" => {
            let (src, dest) = match (rest.first(), rest.get(1)) {
                (Some(s), Some(d)) => (PathBuf::from(s), d.as_str()),
                _ => usage(),
            };
            if let Err(e) = sys.stage_file(&src, dest) {
                return fail(e);
            }
            if let Err(e) = sys.write_manifest_file() {
                return fail(e);
            }
            println!("staged {} -> {}", src.display(), dest);
        }
        "stage-dir" => {
            let (src, dest) = match (rest.first(), rest.get(1)) {
                (Some(s), Some(d)) => (PathBuf::from(s), d.as_str()),
                _ => usage(),
            };
            match sys.stage_dir(&src, dest) {
                Ok(n) => {
                    if let Err(e) = sys.write_manifest_file() {
                        return fail(e);
                    }
                    println!(
                        "staged dir {} -> {} ({} manifest entries)",
                        src.display(),
                        dest,
                        n
                    )
                }
                Err(e) => return fail(e),
            }
        }
        "list" => {
            for e in sys.manifest() {
                println!("{}\t{}\t{}", e.size, e.dest, e.source.display());
            }
        }
        "stats" => {
            println!("root: {}", sys.root().display());
            println!("entries: {}", sys.manifest().len());
            println!("total bytes: {}", sys.total_bytes());
        }
        "manifest" => match sys.write_manifest_file() {
            Ok(p) => println!("wrote {}", p.display()),
            Err(e) => return fail(e),
        },
        "verify" => {
            let problems = sys.verify();
            if problems.is_empty() {
                println!("ok: {} entries verified", sys.manifest().len());
            } else {
                for p in &problems {
                    eprintln!("{p}");
                }
                eprintln!("{} problem(s) in {}", problems.len(), sys.root().display());
                return ExitCode::FAILURE;
            }
        }
        _ => usage(),
    }
    ExitCode::SUCCESS
}
