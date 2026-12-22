//! What the tests of ink-tools share: the dictionary, a backend for each
//! caller, and a tool call without a runtime.
#![allow(
    dead_code,
    clippy::expect_used,
    reason = "test helpers; each test file uses a part"
)]

use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use ink_core::{Dictionary, Index};
use ink_tools::{Glossary, REGISTRY};
use serde_json::Value;

const DICTIONARY: &str = include_str!("../../../../data/dictionary.json");

/// The whole dictionary, built once per test.
pub fn index() -> Rc<Index> {
    let dictionary = Dictionary::from_json(DICTIONARY).expect("the committed dictionary parses");
    Rc::new(Index::new(dictionary))
}

/// Runs a future that never waits (the tools do no I/O).
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(out) = future.as_mut().poll(&mut cx) {
            return out;
        }
    }
}

/// Calls tool `name` with `input` on `backend`: `Ok(output)` or the error
/// as `(status, code)`.
pub fn call(backend: &Glossary, name: &str, input: Value) -> Result<Value, (u16, &'static str)> {
    let tool = REGISTRY.tool(name).expect("the tool exists");
    match block_on(tool.call(backend, input)) {
        Ok(raw) => Ok(serde_json::from_str(raw.get()).expect("the output is JSON")),
        Err(e) => Err((e.status(), e.code)),
    }
}
