//! Repository tasks, run with `cargo xtask <task>`.
//!
//! - `seed [--out <file>]`: writes the D1 seed SQL from
//!   `data/dictionary.json` (default `target/seed/dictionary.sql`). Apply it
//!   with `wrangler d1 execute DB --file <file>` (see docs/RUNBOOK.md).
//! - `import-keys <export.csv> <out.sql>`: writes the D1 import of the
//!   active keys of the old `api_keys` table (`import.rs`). Both files
//!   must be outside the repository; the report holds counts only.

mod csv;
mod import;
mod seed;
mod sql;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str =
    "usage: cargo xtask seed [--out <file>]\n       cargo xtask import-keys <export.csv> <out.sql>";

/// The repository root: the parent of this crate's folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// Whether `path` (a file that may not exist yet) is inside the
/// repository, after symbolic links are resolved.
fn inside_repository(path: &Path) -> Result<bool, String> {
    let parent = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let parent = parent
        .canonicalize()
        .map_err(|_| format!("{}: the folder does not exist", parent.display()))?;
    let root = root().canonicalize().map_err(|e| e.to_string())?;
    Ok(parent.starts_with(&root))
}

/// `import-keys`: reads the export, writes the SQL (mode 0600 on Unix),
/// and reports counts.
fn import_keys(export: &Path, out: &Path) -> Result<String, String> {
    for path in [export, out] {
        if inside_repository(path)? {
            return Err(format!(
                "{}: refused inside the repository; the export holds addresses and hashes",
                path.display()
            ));
        }
    }
    let csv = std::fs::read_to_string(export).map_err(|e| format!("{}: {e}", export.display()))?;
    let found = import::import(&csv)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options
        .open(out)
        .map_err(|e| format!("{}: {e}", out.display()))?;
    std::io::Write::write_all(&mut file, found.sql.as_bytes())
        .map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(format!("{}: {}", out.display(), found.report()))
}

fn run(args: &[String]) -> Result<String, String> {
    if let [task, export, out] = args
        && task == "import-keys"
    {
        return import_keys(Path::new(export), Path::new(out));
    }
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
        "{}: data version {}, {} entries, {} domains, {} pieces, {} statements, longest {} bytes",
        out.display(),
        seed.version,
        dict.entries.len(),
        dict.domains.len(),
        seed.chunks.len(),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_inside_the_repository_are_refused() {
        assert_eq!(inside_repository(&root().join("keys.sql")), Ok(true));
        assert_eq!(inside_repository(&root().join("crates/../x.csv")), Ok(true));
        let outside = std::env::temp_dir().join("keys.sql");
        assert_eq!(inside_repository(&outside), Ok(false));
        let refused = import_keys(&outside, &root().join("target/keys.sql"));
        assert!(refused.is_err_and(|e| e.contains("refused inside the repository")));
    }
}
