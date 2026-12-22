//! The Cloudflare Worker of Inkoranyamuga. It reads the dictionary from D1
//! once per isolate and answers the dictionary routes of the Next.js app
//! with the same JSON (see [`routes`]).
//!
//! Only `glue.rs` uses the Workers runtime; it is compiled for wasm32 only.
//! Everything else runs and is tested natively:
//! - [`routes`]: the routes as plain functions, request in, reply out.
//! - [`params`]: the query string, read as `URLSearchParams` and `parseInt`.
//! - [`body`]: the JSON bodies, in the field order of today.
//! - [`auth`]: the key gate of the legacy routes (401 until ticket 03).
//! - [`chunks`]: the stored index from its D1 pieces.
//! - [`cache`]: the index of one isolate; a failed load is not stored.

pub mod auth;
pub mod body;
pub mod cache;
pub mod chunks;
pub mod pages;
pub mod params;
pub mod routes;

#[cfg(target_arch = "wasm32")]
mod glue;
