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

/// `import-keys`: reads the export, writes the SQL to a new file (mode
/// 0600 on Unix; an existing file is refused), and reports counts.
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
    // A new file only: the mode applies only when the file is made, and an
    // existing file could be readable by others or hold other data.
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(out).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("{}: the file exists; give a new file", out.display())
        }
        _ => format!("{}: {e}", out.display()),
    })?;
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
#[allow(clippy::unwrap_used, reason = "tests")]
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

    #[test]
    fn the_output_is_a_new_file_of_mode_0600_and_an_existing_one_is_refused() {
        let dir = std::env::temp_dir().join(format!("ink-import-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let export = dir.join("export.csv");
        std::fs::write(
            &export,
            "key_hash,key_prefix,name,email,created_at,revoked_at\n",
        )
        .unwrap();
        let existing = dir.join("old.sql");
        std::fs::write(&existing, "kept").unwrap();
        let refused = import_keys(&export, &existing);
        assert!(
            refused.is_err_and(|e| e.contains("exists")),
            "an existing file"
        );
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "kept");
        let new = dir.join("new.sql");
        assert!(import_keys(&export, &new).is_ok());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&new).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
