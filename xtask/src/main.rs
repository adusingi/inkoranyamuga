//! Repository tasks, run with `cargo xtask <task>`.
//!
//! - `seed [--out <file>]`: writes the D1 seed SQL from
//!   `data/dictionary.json` (default `target/seed/dictionary.sql`). Apply it
//!   with `wrangler d1 execute DB --file <file>` (see docs/RUNBOOK.md).

mod seed;
mod sql;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask seed [--out <file>]";

/// The repository root: the parent of this crate's folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

fn run(args: &[String]) -> Result<String, String> {
    let out = match args {
        [task] if task == "seed" => root().join("target/seed/dictionary.sql"),
        [task, flag, file] if task == "seed" && flag == "--out" => PathBuf::from(file),
        _ => return Err(USAGE.to_owned()),
    };
    let source = root().join("data/dictionary.json");
    let json =
        std::fs::read_to_string(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    let dict = ink_core::Dictionary::from_json(&json).map_err(|e| e.to_string())?;
    let seed = seed::seed(&dict);
    seed::check(&seed)?;
    let sql = seed.sql();
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // Write only when the text changed, so a second run leaves the file
    // (and its time stamp) as it is.
    if std::fs::read_to_string(&out).ok().as_deref() != Some(sql.as_str()) {
        std::fs::write(&out, &sql).map_err(|e| format!("{}: {e}", out.display()))?;
    }
    Ok(format!(
        "{}: data version {}, {} entries, {} domains, {} pieces, form 2 version {} \
         in {} chunks, {} statements, longest {} bytes",
        out.display(),
        seed.version,
        dict.entries.len(),
        dict.domains.len(),
        seed.chunks.len(),
        seed.version_2,
        seed.chunks_2.len(),
        seed.statements.len(),
        seed.longest_statement()
    ))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("xtask: {problem}");
            ExitCode::FAILURE
        }
    }
}
