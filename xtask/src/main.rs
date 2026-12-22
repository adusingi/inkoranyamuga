//! Repository tasks, run with `cargo xtask <task>`.
//!
//! - `seed [--out <file>]`: writes the D1 seed SQL from
//!   `data/dictionary.json` (default `target/seed/dictionary.sql`). Apply it
//!   with `wrangler d1 execute DB --file <file>` (see docs/RUNBOOK.md).
//! - `import-keys <export.csv> <out.sql>`: writes the D1 import of the
//!   active keys of the old `api_keys` table (`import.rs`), and its check
//!   (`check.rs`) beside it as `<out>.check.sql`.
//! - `import-keys --revokes <export.csv> <out.sql>`: writes the revokes of
//!   a second export (`revoke.rs`) and their check.
//!
//! The files of `import-keys` must be outside the repository and are new
//! files of mode 0600; the report holds counts only.

mod check;
mod csv;
mod import;
mod revoke;
mod seed;
mod sql;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: cargo xtask seed [--out <file>]
       cargo xtask import-keys [--revokes] <export.csv> <out.sql>";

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

/// The check file beside `out`: `keys.sql` gives `keys.check.sql`.
fn check_path(out: &Path) -> PathBuf {
    let name = out
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let stem = name.strip_suffix(".sql").unwrap_or(&name);
    out.with_file_name(format!("{stem}.check.sql"))
}

/// Writes `text` to a new file of mode 0600 on Unix: the mode applies only
/// when the file is made, and an existing file could be readable by others
/// or hold other data.
fn write_new(path: &Path, text: &str) -> Result<(), String> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = options.open(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => {
            format!("{}: the file exists; give a new file", path.display())
        }
        _ => format!("{}: {e}", path.display()),
    })?;
    std::io::Write::write_all(&mut file, text.as_bytes())
        .map_err(|e| format!("{}: {e}", path.display()))
}

/// `import-keys`: reads the export, writes the SQL and its check to new
/// files, and reports counts. With `revokes`, the revokes of the export.
fn import_keys(export: &Path, out: &Path, revokes: bool) -> Result<String, String> {
    let check = check_path(out);
    for path in [export, out, &check] {
        if inside_repository(path)? {
            return Err(format!(
                "{}: refused inside the repository; the export holds addresses and hashes",
                path.display()
            ));
        }
    }
    for path in [out, &check] {
        if path.exists() {
            return Err(format!(
                "{}: the file exists; give a new file",
                path.display()
            ));
        }
    }
    let csv = std::fs::read_to_string(export).map_err(|e| format!("{}: {e}", export.display()))?;
    let (sql, check_sql, report) = if revokes {
        let found = revoke::revokes(&csv)?;
        (
            found.sql.clone(),
            check::revoked(&found.revoked_rows)?,
            found.report(),
        )
    } else {
        let found = import::import(&csv)?;
        (
            found.sql.clone(),
            check::imported(&found.written_rows)?,
            found.report(),
        )
    };
    write_new(out, &sql)?;
    write_new(&check, &check_sql)?;
    Ok(format!(
        "{}: {report}\ncheck: {} (run it with `wrangler d1 execute … --command`)",
        out.display(),
        check.display()
    ))
}

fn run(args: &[String]) -> Result<String, String> {
    if let [task, export, out] = args
        && task == "import-keys"
    {
        return import_keys(Path::new(export), Path::new(out), false);
    }
    if let [task, flag, export, out] = args
        && task == "import-keys"
        && flag == "--revokes"
    {
        return import_keys(Path::new(export), Path::new(out), true);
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
        let refused = import_keys(&outside, &root().join("target/keys.sql"), false);
        assert!(refused.is_err_and(|e| e.contains("refused inside the repository")));
    }

    #[test]
    fn both_outputs_are_new_files_of_mode_0600_and_an_existing_one_is_refused() {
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
        let refused = import_keys(&export, &existing, false);
        assert!(
            refused.is_err_and(|e| e.contains("exists")),
            "an existing file"
        );
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "kept");
        // An existing check file: nothing is written.
        std::fs::write(dir.join("taken.check.sql"), "kept").unwrap();
        assert!(import_keys(&export, &dir.join("taken.sql"), false).is_err());
        assert!(!dir.join("taken.sql").exists());
        for (name, revokes) in [("new.sql", false), ("revokes.sql", true)] {
            let new = dir.join(name);
            assert!(import_keys(&export, &new, revokes).is_ok());
            let check = check_path(&new);
            assert!(check.to_string_lossy().ends_with(".check.sql"));
            #[cfg(unix)]
            for path in [&new, &check] {
                use std::os::unix::fs::PermissionsExt;
                let mode = std::fs::metadata(path).unwrap().permissions().mode();
                assert_eq!(mode & 0o777, 0o600, "{}", path.display());
            }
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_check_file_sits_beside_the_output() {
        assert_eq!(
            check_path(Path::new("/x/keys.sql")),
            Path::new("/x/keys.check.sql")
        );
        assert_eq!(
            check_path(Path::new("/x/keys")),
            Path::new("/x/keys.check.sql")
        );
    }
}
