//! Fakes of the host ports: a rate-limit counter that really counts, and a
//! key store that runs `FIND_ACTIVE_TOKEN` on rows that `api_tokens::sql`
//! builds.
#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers; each test file uses a part"
)]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use api_tokens::sql::{self, CreateMode, FoundRow, Statement, Value};
use api_tokens::{NewToken, TokenFormat};
use ink_core::{Dictionary, Index};
use ink_worker::caller::{APP, KEY_PREFIX, Store, StoreError};
use rate_limit::{Count, Counter, Key, Level};

const DICTIONARY: &str = include_str!("../../../../data/dictionary.json");

/// The whole dictionary.
pub fn index() -> Rc<Index> {
    Rc::new(Index::new(Dictionary::from_json(DICTIONARY).unwrap()))
}

/// Runs a future that never waits.
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(out) = future.as_mut().poll(&mut cx) {
            return out;
        }
    }
}

/// Counts each key at each level within one period, with the limit of the
/// level, as the binding of the same name does.
#[derive(Default)]
pub struct Limiter {
    counts: RefCell<HashMap<(String, String), u32>>,
}

impl Limiter {
    /// The calls of `key` at level `name`.
    pub fn count_of(&self, name: &str, key: &str) -> u32 {
        let counts = self.counts.borrow();
        counts
            .get(&(name.to_owned(), key.to_owned()))
            .copied()
            .unwrap_or(0)
    }
}

impl Counter for Limiter {
    async fn count(&self, level: &Level, key: Key<'_>) -> Count {
        let mut counts = self.counts.borrow_mut();
        let n = counts
            .entry((level.name().to_owned(), key.as_str().to_owned()))
            .or_default();
        *n += 1;
        if *n <= level.limit() {
            Count::Within
        } else {
            Count::Over
        }
    }
}

struct Row {
    id: i64,
    app: String,
    digest: Vec<u8>,
    revoked: bool,
}

/// The `api_tokens` table in memory.
#[derive(Default)]
pub struct Keys {
    rows: RefCell<Vec<Row>>,
    lookups: Cell<usize>,
    used: RefCell<Vec<i64>>,
    /// Every lookup fails.
    pub failing: bool,
}

impl Keys {
    /// A new key of `app`, stored (revoked or not); its text.
    pub fn add(&self, app: &str, revoked: bool) -> String {
        let token: NewToken = TokenFormat::new(KEY_PREFIX).unwrap().generate().unwrap();
        let batch = sql::create(
            app,
            "person@example.com",
            &token,
            "test",
            CreateMode::AtMost(10),
            1,
        )
        .unwrap();
        let digest = batch.statements()[0]
            .params()
            .iter()
            .find_map(|v| match v {
                Value::Blob(d) => Some(d.to_vec()),
                _ => None,
            })
            .unwrap();
        let mut rows = self.rows.borrow_mut();
        let id = i64::try_from(rows.len()).unwrap() + 1;
        rows.push(Row {
            id,
            app: app.to_owned(),
            digest,
            revoked,
        });
        token.reveal().to_owned()
    }

    /// An active key of this app.
    pub fn active(&self) -> String {
        self.add(APP, false)
    }

    /// The ids that admitted requests used, in order.
    pub fn used(&self) -> Vec<i64> {
        self.used.borrow().clone()
    }

    /// The number of lookups.
    pub fn lookups(&self) -> usize {
        self.lookups.get()
    }
}

impl Store for Keys {
    fn used(&self, token: &api_tokens::sql::ActiveToken) {
        self.used.borrow_mut().push(token.id());
    }

    async fn first_row(&self, statement: &Statement<'_>) -> Result<Option<FoundRow>, StoreError> {
        self.lookups.set(self.lookups.get() + 1);
        if self.failing {
            return Err(StoreError::Database);
        }
        assert_eq!(statement.sql(), sql::FIND_ACTIVE_TOKEN);
        let [Value::Text(app), Value::Blob(digest)] = statement.params() else {
            panic!("?1 app, ?2 digest");
        };
        let rows = self.rows.borrow();
        let row = rows
            .iter()
            .find(|r| r.app == *app && r.digest == *digest && !r.revoked);
        Ok(row.map(|r| FoundRow {
            id: r.id,
            principal: "person@example.com".to_owned(),
            digest: r.digest.clone(),
            last_used_at: None,
        }))
    }
}
