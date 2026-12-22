//! Who calls, and may they: the rate limits (kit crate `rate-limit`) and
//! the API keys (kit crate `api-tokens`), in the order of the kit README
//! (`agent-surface`, step 4): the client at the outer level, then the key
//! lookup, then the level of the caller.
//!
//! | Level | Binding | Limit | Key |
//! | --- | --- | --- | --- |
//! | [`SITE`] (outer) | `RATE_LIMIT_SITE` | 300 a minute | client |
//! | [`ANONYMOUS`] | `RATE_LIMIT_ANONYMOUS` | 30 a minute | client |
//! | [`KEY`] | `RATE_LIMIT_KEY` | 120 a minute | key row id |
//! | [`LEGACY`] | `RATE_LIMIT_LEGACY` | 30 a minute | key row id |
//! | [`CONTACT`] | `RATE_LIMIT_CONTACT` | 5 a minute | client (contact messages) |
//! | [`SIGN_IN`] | `RATE_LIMIT_SIGN_IN` | 10 a minute | client (sign-in emails) |
//!
//! Each level is a binding of its own in `wrangler.jsonc`, with the same
//! name, limit and period. The client is `CF-Connecting-IP`.

use agent_surface::Admission;
use api_tokens::sql::{self, ActiveToken, FoundRow, Statement, TouchInterval};
use api_tokens::{PresentedToken, TokenFormat};
use ink_tools::Limits;
use rate_limit::{
    Admitted, ClientKey, Counter, Denied, Level, Levels, OnFailure, Period, TokenKey, admit,
    check_client,
};

use crate::auth;
use crate::routes::Reply;

/// The app of the key rows (`api_tokens.app`).
pub const APP: &str = "inkoranyamuga";

/// The prefix of every key; the keys of the Next.js app have it too.
pub const KEY_PREFIX: &str = "ink_live_";

/// Every request of a client: the pages and the outer level before a key
/// lookup (map decision N2). A counter failure lets the request pass.
pub const SITE: Level = Level::new("RATE_LIMIT_SITE", 300, Period::Sixty, OnFailure::Allow);
/// A caller of `/api/v1`, MCP or UTCP without a key (map decision D6).
pub const ANONYMOUS: Level =
    Level::new("RATE_LIMIT_ANONYMOUS", 30, Period::Sixty, OnFailure::Refuse);
/// A caller with an active key (map decision D6).
pub const KEY: Level = Level::new("RATE_LIMIT_KEY", 120, Period::Sixty, OnFailure::Refuse);
/// A key on the legacy routes (map decision D8).
pub const LEGACY: Level = Level::new("RATE_LIMIT_LEGACY", 30, Period::Sixty, OnFailure::Refuse);

/// Messages of the contact form from one client (ticket 05, decision
/// 11). A counter failure refuses: no mail without a count.
pub const CONTACT: Level = Level::new("RATE_LIMIT_CONTACT", 5, Period::Sixty, OnFailure::Refuse);

/// Sign-in emails asked by one client, in front of the limits of
/// `passwordless-auth` (its README, risk 4). A counter failure refuses.
pub const SIGN_IN: Level = Level::new("RATE_LIMIT_SIGN_IN", 10, Period::Sixty, OnFailure::Refuse);

/// The levels of the agent surface.
const SURFACE_LEVELS: Levels = Levels {
    outer: SITE,
    anonymous: ANONYMOUS,
    token: KEY,
};

/// The levels of the legacy routes. A legacy request without a key is
/// never counted at `anonymous` (see [`legacy`]).
const LEGACY_LEVELS: Levels = Levels {
    outer: SITE,
    anonymous: ANONYMOUS,
    token: LEGACY,
};

/// The challenge of a key that is malformed, unknown, revoked or of
/// another app.
pub const INVALID_TOKEN: &str = "Bearer error=\"invalid_token\"";

/// A failure of the key store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    /// `api-tokens` refused a value or a stored row.
    Refused,
    /// The database did not answer.
    Database,
}

impl From<api_tokens::Error> for StoreError {
    fn from(_: api_tokens::Error) -> Self {
        Self::Refused
    }
}

/// The key store: D1 on a Worker, a fake in the tests.
#[expect(async_fn_in_trait, reason = "Workers futures are not Send")]
pub trait Store {
    /// Runs `statement` (`api_tokens::sql::FIND_ACTIVE_TOKEN`) and gives
    /// its first row.
    ///
    /// # Errors
    ///
    /// The database failed.
    async fn first_row(&self, statement: &Statement<'_>) -> Result<Option<FoundRow>, StoreError>;

    /// An admitted request used `token`: the host writes "last used"
    /// with [`touch`], after the reply (`wait_until` on a Worker). A
    /// refused request never calls it.
    fn used(&self, token: &ActiveToken);
}

/// The statement that writes "last used" of `token` at `now` (Unix
/// seconds), or `None` when its last write is younger than the default
/// interval of `api-tokens` (one hour), so the host saves the write.
pub fn touch(token: &ActiveToken, now: i64) -> Option<Statement<'static>> {
    sql::touch(APP, token, TouchInterval::default(), now)
        .ok()
        .flatten()
}

/// The format of the keys.
fn format() -> Result<TokenFormat, StoreError> {
    Ok(TokenFormat::new(KEY_PREFIX)?)
}

/// The lookup of `admit`: the active key of this app with this digest.
async fn find_token(
    store: &impl Store,
    presented: PresentedToken,
) -> Result<Option<(TokenKey, ActiveToken)>, StoreError> {
    let find = sql::find_active(APP, &presented)?;
    let Some(row) = store.first_row(&find.statement()).await? else {
        return Ok(None);
    };
    let active = find.accepted(row)?;
    Ok(Some((TokenKey::new(&active.id().to_string()), active)))
}

/// The caller of a request to the agent surface: its admission and its
/// result limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Caller {
    /// The decision for `Registry::handle`.
    pub admission: Admission,
    /// The result limits of the caller.
    pub limits: Limits,
}

/// The caller of a request to the agent surface, from the raw values of
/// `CF-Connecting-IP`, `Authorization` and `X-API-Key`. A key is read with
/// the rules of `api-tokens`: `Bearer` in any case, or `X-API-Key`.
///
/// # Errors
///
/// The key lookup failed; the host answers 503.
pub async fn surface(
    counter: &impl Counter,
    store: &impl Store,
    address: Option<&str>,
    authorization: Option<&str>,
    x_api_key: Option<&str>,
) -> Result<Caller, StoreError> {
    let client = ClientKey::from_address(address);
    let presented = format()?.from_headers(authorization, x_api_key);
    let admitted = admit(
        counter,
        &SURFACE_LEVELS,
        &client,
        presented,
        async |token| find_token(store, token).await,
    )
    .await;
    let (admission, limits) = match admitted {
        Ok(Admitted::Anonymous) => (Admission::Anonymous, Limits::ANONYMOUS),
        Ok(Admitted::Token(token)) => {
            store.used(&token);
            (Admission::Allowed, Limits::KEY)
        }
        Err(Denied::Limited(refusal)) => {
            let retry_after_secs = refusal.retry_after_secs();
            (
                Admission::RateLimited { retry_after_secs },
                Limits::ANONYMOUS,
            )
        }
        Err(Denied::UnknownToken) => {
            let challenge = INVALID_TOKEN.to_owned();
            (Admission::Unauthorized { challenge }, Limits::ANONYMOUS)
        }
        Err(Denied::Lookup(error)) => return Err(error),
    };
    Ok(Caller { admission, limits })
}

/// The limit of a web page (map decision N2): the client at [`SITE`],
/// the outer level of the API too, so one client has one budget.
///
/// # Errors
///
/// The seconds of `Retry-After` when the client is over the limit.
pub async fn page(counter: &impl Counter, address: Option<&str>) -> Result<(), u32> {
    let client = ClientKey::from_address(address);
    check_client(counter, &SITE, &client)
        .await
        .map_err(|refusal| refusal.retry_after_secs())
}

/// The send limit of the contact form: the client at [`CONTACT`].
///
/// # Errors
///
/// The seconds of `Retry-After` when the client sent its five messages
/// of this minute, or the counter failed.
pub async fn contact(counter: &impl Counter, address: Option<&str>) -> Result<(), u32> {
    client_at(counter, &CONTACT, address).await
}

/// The limit of `POST /sign-in`: the client at [`SIGN_IN`], before any
/// storage write (`passwordless-auth` README, risk 4). It never depends on
/// the typed address.
///
/// # Errors
///
/// The seconds of `Retry-After` when the client asked ten times in this
/// minute, or the counter failed.
pub async fn sign_in(counter: &impl Counter, address: Option<&str>) -> Result<(), u32> {
    client_at(counter, &SIGN_IN, address).await
}

async fn client_at(
    counter: &impl Counter,
    level: &Level,
    address: Option<&str>,
) -> Result<(), u32> {
    let client = ClientKey::from_address(address);
    check_client(counter, level, &client)
        .await
        .map_err(|refusal| refusal.retry_after_secs())
}

/// A refused legacy request: the reply of today, and `Retry-After` for a
/// 429.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// Status and body.
    pub reply: Reply,
    /// The seconds of the `Retry-After` header, for a 429.
    pub retry_after: Option<u32>,
}

impl Refused {
    fn reply(reply: Reply) -> Self {
        Self {
            reply,
            retry_after: None,
        }
    }
}

/// The key gate of the legacy routes, with the header rules of
/// `requireApiKey` (see [`auth::sent_key`]) and the bodies of today.
///
/// - No key: the client at the outer level, then 401 "API key required".
/// - A key: [`admit`] with the outer level, the lookup and [`LEGACY`]:
///   401 "Invalid or revoked API key." or 429 with today's body.
///
/// # Errors
///
/// The reply when the request must stop. A failed lookup is a 500.
pub async fn legacy(
    counter: &impl Counter,
    store: &impl Store,
    address: Option<&str>,
    authorization: Option<&str>,
    x_api_key: Option<&str>,
) -> Result<(), Refused> {
    let client = ClientKey::from_address(address);
    let limited = |seconds| Refused {
        reply: auth::rate_limited(),
        retry_after: Some(seconds),
    };
    let Some(key) = auth::sent_key(authorization, x_api_key) else {
        return match check_client(counter, &SITE, &client).await {
            Ok(()) => Err(Refused::reply(auth::key_required())),
            Err(refusal) => Err(limited(refusal.retry_after_secs())),
        };
    };
    let format = format().map_err(|_| Refused::reply(auth::internal()))?;
    let presented = format.parse(key).map(Some);
    let admitted = admit(counter, &LEGACY_LEVELS, &client, presented, async |token| {
        find_token(store, token).await
    })
    .await;
    match admitted {
        Ok(Admitted::Token(token)) => {
            store.used(&token);
            Ok(())
        }
        // `presented` is never `Ok(None)`; refuse if it ever is.
        Ok(Admitted::Anonymous) => Err(Refused::reply(auth::key_required())),
        Err(Denied::Limited(refusal)) => Err(limited(refusal.retry_after_secs())),
        Err(Denied::UnknownToken) => Err(Refused::reply(auth::key_invalid())),
        Err(Denied::Lookup(_)) => Err(Refused::reply(auth::internal())),
    }
}
