//! The Cloudflare Worker of Inkoranyamuga. It reads the dictionary from D1
//! once per isolate and answers the dictionary routes of the Next.js app
//! with the same JSON (see [`routes`]).
//!
//! Only `glue.rs`, `kit_glue.rs` and `account_glue/` use the Workers runtime; they are
//! compiled for wasm32 only.
//! Everything else runs and is tested natively:
//! - [`account`]: sign-in, the keys of an account and the contact form.
//! - [`routes`]: the routes as plain functions, request in, reply out.
//! - [`params`]: the query string, read as `URLSearchParams` and `parseInt`.
//! - [`body`]: the JSON bodies, in the field order of today.
//! - [`auth`]: the header rule and the replies of the legacy key gate.
//! - [`caller`]: rate limits and API keys, for the legacy routes and the
//!   agent surface.
//! - [`surface`]: the agent surface of `ink-tools` behind [`caller`].
//! - [`chunks`]: the stored index from its D1 pieces.
//! - [`cache`]: the index of one isolate; a failed load is not stored.
//! - [`robots`]: `noindex, nofollow` on every answer of the preview.

pub mod account;
pub mod auth;
pub mod body;
pub mod cache;
pub mod caller;
pub mod chunks;
pub mod mail_limits;
pub mod pages;
pub mod params;
pub mod robots;
pub mod routes;
pub mod surface;

#[cfg(target_arch = "wasm32")]
mod account_glue;
#[cfg(target_arch = "wasm32")]
mod glue;
#[cfg(target_arch = "wasm32")]
mod kit_glue;
