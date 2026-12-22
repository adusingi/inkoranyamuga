//! The D1 adapter for the statements of `passwordless_auth::sql`,
//! `api_tokens::sql` and `account::contact_limit` (their READMEs, "Use it in a Worker with D1"). Each
//! statement is one atomic unit and each batch is one D1 `batch` (one
//! transaction); nothing else is atomic. Errors never hold a value.

use js_sys::Uint8Array;
use serde::de::DeserializeOwned;
use wasm_bindgen::JsValue;
use worker::{D1Database, D1PreparedStatement, D1Result, Result};

/// A statement of a kit crate: its SQL and its parameters as D1 binds
/// them. Integers are all below 2^53, so a JavaScript number holds them.
pub(crate) trait Bind {
    /// The SQL text, a constant of the kit.
    fn sql(&self) -> &'static str;
    /// The parameters in the order of `?1`, `?2`, …
    fn values(&self) -> Vec<JsValue>;
}

#[allow(
    clippy::cast_precision_loss,
    reason = "the kit keeps integers below 2^53"
)]
fn number(n: i64) -> JsValue {
    JsValue::from_f64(n as f64)
}

impl Bind for passwordless_auth::sql::Statement<'_> {
    fn sql(&self) -> &'static str {
        passwordless_auth::sql::Statement::sql(self)
    }

    fn values(&self) -> Vec<JsValue> {
        use passwordless_auth::sql::Value;
        let value = |v: &Value<'_>| match *v {
            Value::Null => JsValue::NULL,
            Value::Integer(n) => number(n),
            Value::Text(text) => JsValue::from_str(text),
            Value::Blob(bytes) => Uint8Array::from(bytes).into(),
        };
        self.params().iter().map(value).collect()
    }
}

impl Bind for api_tokens::sql::Statement<'_> {
    fn sql(&self) -> &'static str {
        api_tokens::sql::Statement::sql(self)
    }

    fn values(&self) -> Vec<JsValue> {
        use api_tokens::sql::Value;
        let value = |v: &Value<'_>| match *v {
            Value::Integer(n) => number(n),
            Value::Text(text) => JsValue::from_str(text),
            Value::Blob(bytes) => Uint8Array::from(bytes).into(),
        };
        self.params().iter().map(value).collect()
    }
}

impl Bind for crate::account::contact_limit::Statement<'_> {
    fn sql(&self) -> &'static str {
        crate::account::contact_limit::Statement::sql(self)
    }

    fn values(&self) -> Vec<JsValue> {
        use crate::account::contact_limit::Param;
        let value = |v: &Param<'_>| match *v {
            Param::Integer(n) => number(n),
            Param::Blob(bytes) => Uint8Array::from(&bytes[..]).into(),
        };
        self.params().iter().map(value).collect()
    }
}

fn prepare(db: &D1Database, statement: &impl Bind) -> Result<D1PreparedStatement> {
    db.prepare(statement.sql()).bind(&statement.values())
}

/// Runs one statement and gives its rows.
pub(crate) async fn rows<T: DeserializeOwned>(
    db: &D1Database,
    statement: &impl Bind,
) -> Result<Vec<T>> {
    prepare(db, statement)?.all().await?.results()
}

/// Runs one statement and gives at most one row; more is an error.
pub(crate) async fn one<T: DeserializeOwned>(
    db: &D1Database,
    statement: &impl Bind,
) -> Result<Option<T>> {
    let mut found = rows(db, statement).await?;
    match found.len() {
        0 | 1 => Ok(found.pop()),
        _ => Err("statement returned more than one row".into()),
    }
}

/// Runs one statement for its effect; gives the number of changed rows.
pub(crate) async fn run(db: &D1Database, statement: &impl Bind) -> Result<usize> {
    let result = prepare(db, statement)?.run().await?;
    Ok(result.meta()?.and_then(|meta| meta.changes).unwrap_or(0))
}

/// Runs the statements as ONE D1 batch: all or nothing.
pub(crate) async fn batch<B: Bind>(db: &D1Database, statements: &[B]) -> Result<Vec<D1Result>> {
    let prepared = statements
        .iter()
        .map(|statement| prepare(db, statement))
        .collect::<Result<Vec<_>>>()?;
    db.batch(prepared).await
}

/// The rows of result `index` of a batch.
pub(crate) fn batch_rows<T: DeserializeOwned>(
    results: &[D1Result],
    index: usize,
) -> Result<Vec<T>> {
    results
        .get(index)
        .ok_or_else(|| worker::Error::from("missing batch result"))?
        .results()
}
