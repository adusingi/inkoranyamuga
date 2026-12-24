//! The stored index from its D1 pieces (`migrations/0001_dictionary.sql`,
//! `migrations/0007_dictionary_forms.sql`).

use std::fmt;

use ink_core::Index;

/// The one statement that reads the current version of stored form 3
/// (`ink-index/3|`, ticket 22): the pointer row of the form and its pieces
/// together, so a seed that runs at the same time cannot mix two versions.
/// `dictionary_current` names the form 2 of the same data, for the Workers
/// before ticket 22.
pub const SELECT_CURRENT: &str = "SELECT c.version AS version, c.seq AS seq, c.body AS body, \
     f.chunks AS chunks, f.bytes AS bytes \
     FROM dictionary_forms f JOIN dictionary_chunks c ON c.version = f.version \
     WHERE f.form = 3 ORDER BY c.seq";

/// One row of [`SELECT_CURRENT`].
#[derive(Debug, Clone)]
pub struct ChunkRow {
    /// The data version.
    pub version: String,
    /// The position of the piece, from 0.
    pub seq: u32,
    /// The piece, as UTF-8 bytes: the glue copies the JavaScript string
    /// with `TextEncoder`, in one step.
    pub body: Vec<u8>,
    /// The number of pieces of the version.
    pub chunks: u32,
    /// The length of the joined text in bytes.
    pub bytes: u64,
}

/// Why the dictionary did not load. The client never sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadProblem {
    /// D1 failed, or a row did not have the expected columns.
    Storage,
    /// No version is current: the database is not seeded.
    NotSeeded,
    /// The pieces do not make the whole text of the version.
    Incomplete,
    /// The text is not UTF-8, or not a valid stored index.
    Invalid,
}

impl fmt::Display for LoadProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Storage => "the D1 query failed",
            Self::NotSeeded => "no dictionary version is current (run the seed)",
            Self::Incomplete => "the pieces do not make the whole text",
            Self::Invalid => "the stored text is not a valid index",
        })
    }
}

/// The text of the rows, which must be pieces 0, 1, 2 … of one version,
/// all of them, with the length that the pointer row gives.
///
/// # Errors
///
/// [`LoadProblem::NotSeeded`] without rows; [`LoadProblem::Incomplete`]
/// when a piece is missing, foreign or out of order, or the length differs;
/// [`LoadProblem::Invalid`] when the joined bytes are not UTF-8.
pub fn join(rows: &[ChunkRow]) -> Result<String, LoadProblem> {
    let first = rows.first().ok_or(LoadProblem::NotSeeded)?;
    let complete = rows.len() == first.chunks as usize
        && (0u32..).zip(rows).all(|(seq, row)| {
            row.seq == seq && row.version == first.version && row.chunks == first.chunks
        });
    if !complete {
        return Err(LoadProblem::Incomplete);
    }
    let mut text = Vec::with_capacity(rows.iter().map(|r| r.body.len()).sum());
    for row in rows {
        text.extend_from_slice(&row.body);
    }
    if text.len() as u64 != first.bytes {
        return Err(LoadProblem::Incomplete);
    }
    String::from_utf8(text).map_err(|_| LoadProblem::Invalid)
}

/// The index of the rows.
///
/// # Errors
///
/// The problems of [`join`], and [`LoadProblem::Invalid`].
pub fn index(rows: &[ChunkRow]) -> Result<Index, LoadProblem> {
    Index::from_stored(join(rows)?).map_err(|_| LoadProblem::Invalid)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(seq: u32, body: &str, chunks: u32, bytes: u64) -> ChunkRow {
        ChunkRow {
            version: "v1".to_owned(),
            seq,
            body: body.as_bytes().to_vec(),
            chunks,
            bytes,
        }
    }

    #[test]
    fn the_pieces_join_in_order() {
        let rows = [row(0, "ab", 2, 3), row(1, "c", 2, 3)];
        assert_eq!(join(&rows), Ok("abc".to_owned()));
        // A character in two pieces: whole again after the join.
        let rows = [row(0, "", 2, 2), row(1, "é", 2, 2)];
        let (a, b) = rows[1].body.split_at(1);
        let rows = [
            ChunkRow {
                body: a.to_vec(),
                ..rows[0].clone()
            },
            ChunkRow {
                body: b.to_vec(),
                ..rows[1].clone()
            },
        ];
        assert_eq!(join(&rows), Ok("é".to_owned()));
    }

    #[test]
    fn a_missing_or_foreign_piece_is_refused() {
        assert_eq!(join(&[]), Err(LoadProblem::NotSeeded));
        let cases = [
            vec![row(0, "ab", 2, 3)],
            vec![row(0, "ab", 2, 3), row(2, "c", 2, 3)],
            vec![row(0, "ab", 2, 4), row(1, "c", 2, 4)],
            vec![row(0, "ab", 1, 3), row(1, "c", 1, 3)],
            vec![
                row(0, "ab", 2, 3),
                ChunkRow {
                    version: "v2".to_owned(),
                    ..row(1, "c", 2, 3)
                },
            ],
        ];
        for rows in cases {
            assert_eq!(join(&rows), Err(LoadProblem::Incomplete), "{rows:?}");
        }
        assert_eq!(
            index(&[row(0, "{}", 1, 2)]).err(),
            Some(LoadProblem::Invalid)
        );
        let broken = ChunkRow {
            body: vec![0xC3],
            ..row(0, "", 1, 1)
        };
        assert_eq!(join(&[broken]), Err(LoadProblem::Invalid));
    }
}
