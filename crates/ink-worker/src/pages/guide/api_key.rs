//! Page 2, "Get an API key": the sign-in and key pages as a reader sees
//! them (their words are in `templates/get_api_key.html` and
//! `templates/account/`; a test checks them), a safe place for the key,
//! and a request with it.

use std::rc::Rc;

use ink_core::Index;

use super::boxes::{self, GuideBox, KEY_VAR, Keep, Run};
use crate::pages::answers::As;
use crate::pages::facts::{ANONYMOUS, Tier, WITH_KEY};

/// The page size that the request with the key asks for: above the
/// anonymous maximum, so that the answer shows the key at work.
const ASKED: u32 = 50;
const _: () = assert!(ASKED > ANONYMOUS.max_results && ASKED <= WITH_KEY.max_results);

/// The data of page 2.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKey {
    /// The command that reads the key into [`KEY_VAR`].
    pub read: GuideBox,
    /// A request with the key, and its answer.
    pub send: GuideBox,
    /// The variable.
    pub var: &'static str,
    /// The page size asked for.
    pub asked: u32,
    /// Without a key.
    pub anonymous: Tier,
    /// With a key.
    pub with_key: Tier,
}

/// The data of page 2.
pub fn api_key(origin: &str, index: &Rc<Index>) -> ApiKey {
    let target = format!("/api/v1/terms?q=network&limit={ASKED}");
    ApiKey {
        read: GuideBox::one(
            "read-key",
            Run::Shell,
            format!("read -rs {KEY_VAR} && export {KEY_VAR}"),
        ),
        send: GuideBox::one(
            "send-key",
            Run::Shell,
            boxes::curl_get(origin, &target, true),
        )
        .answer(boxes::get(
            index,
            &target,
            As::Key,
            Keep {
                fields: &[],
                drop: &["results"],
            },
        )),
        var: KEY_VAR,
        asked: ASKED,
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
    }
}
