//! The host of the surface tests: the fakes behind `surface::serve`, and
//! the requests as the glue builds them.
#![allow(dead_code, clippy::unwrap_used, reason = "each test file uses a part")]

use std::cell::Cell;
use std::rc::Rc;

use agent_surface::{Request, Response};
use ink_core::Index;
use ink_worker::surface::serve;
use serde_json::{Value, json};

use crate::fakes::{Keys, Limiter, block_on, index};

pub const ORIGIN: &str = "http://localhost:8791";

pub struct Host {
    pub counter: Limiter,
    pub keys: Keys,
    pub index: Rc<Index>,
    pub loads: Cell<usize>,
}

impl Host {
    pub fn new() -> Self {
        Self {
            counter: Limiter::default(),
            keys: Keys::default(),
            index: index(),
            loads: Cell::new(0),
        }
    }

    pub fn send_from(&self, address: &str, origin: Option<&str>, req: Request) -> Response {
        block_on(serve(
            req,
            origin,
            Some(address),
            &self.counter,
            &self.keys,
            async || {
                self.loads.set(self.loads.get() + 1);
                Some(Rc::clone(&self.index))
            },
        ))
    }

    pub fn send(&self, address: &str, req: Request) -> Response {
        self.send_from(address, Some(ORIGIN), req)
    }
}

/// The request as the glue builds it: the origin comes from the variable.
pub fn get(target: &str) -> Request {
    Request::new("GET", "", target)
}

/// A REST `POST` with a JSON body.
pub fn post(target: &str, body: &Value) -> Request {
    Request::new("POST", "", target)
        .with_header("content-type", "application/json")
        .with_body(body.to_string())
}

pub fn mcp_call(name: &str, arguments: Value) -> Request {
    let body = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}});
    Request::new("POST", "", "/mcp")
        .with_header("content-type", "application/json")
        .with_header("accept", "application/json, text/event-stream")
        .with_header("mcp-protocol-version", "2025-06-18")
        .with_body(body.to_string())
}

pub fn json_of(res: &Response) -> Value {
    serde_json::from_slice(&res.body).unwrap()
}
