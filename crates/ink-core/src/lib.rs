//! Dictionary types and search of Inkoranyamuga.
//!
//! The crate replaces the PostgreSQL search of the Next.js app
//! (`src/lib/search.ts`, `pg_trgm` on `postgres:16-alpine`) with the same
//! results in memory. It has no platform dependency and builds for
//! `wasm32-unknown-unknown`.
//!
//! ```
//! use ink_core::{Dictionary, Index, Order, SearchOptions};
//!
//! let json = r#"[{"entry_id":"x-1","headword_kin":"Mudasobwa",
//!   "english_terms":["Computer"],"french_terms":["Ordinateur"],
//!   "domain":"Ikoranabuhanga rya mudasobwa.","definition_kin":"…"}]"#;
//! let index = Index::new(Dictionary::from_json(json)?);
//! let page = index.search("computr", &SearchOptions::new(Order::ExactFirst));
//! assert_eq!(page.total, 1);
//! assert_eq!(page.hits[0].entry.headword_kin, "Mudasobwa");
//! # Ok::<(), ink_core::LoadError>(())
//! ```

mod codec;
mod dictionary;
mod domains;
mod exact;
mod index;
mod pg_ctype;
mod pg_ctype_tables;
mod search;
mod stored;
mod text;
mod translate;
mod trigram;
mod view;

pub use dictionary::{Dictionary, Domain, Entry, LoadError};
pub use index::Index;
pub use search::{DEFAULT_LIMIT, Hit, MAX_LIMIT, Order, SearchOptions, SearchPage};
pub use text::js_trim;
pub use trigram::similarity;
pub use view::{EntryView, Terms, TermsIter};
