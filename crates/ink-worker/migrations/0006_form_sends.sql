-- forms (kit v0.4.0): `forms::sql::SCHEMA`, unchanged. One row for each
-- message of the contact form and of the correction page that passed the
-- daily limits, written before the send: keyed digests of the stamp, the
-- client and its network, the form name and the time; never an address, a
-- name or a message. tests/schema.rs keeps this file equal to the crate
-- text. The table contact_sends (0005) stays until a later migration
-- removes it: during a deploy the Worker of before still writes to it.
CREATE TABLE IF NOT EXISTS form_sends (
    form TEXT NOT NULL CHECK(typeof(form) = 'text' AND length(form) BETWEEN 1 AND 64),
    stamp_digest BLOB NOT NULL UNIQUE
        CHECK(typeof(stamp_digest) = 'blob' AND length(stamp_digest) = 32),
    client_digest BLOB NOT NULL
        CHECK(typeof(client_digest) = 'blob' AND length(client_digest) = 32),
    network_digest BLOB NOT NULL
        CHECK(typeof(network_digest) = 'blob' AND length(network_digest) = 32),
    sent_at INTEGER NOT NULL CHECK(typeof(sent_at) = 'integer' AND sent_at >= 0)
);
CREATE INDEX IF NOT EXISTS form_sends_client ON form_sends(client_digest, sent_at);
CREATE INDEX IF NOT EXISTS form_sends_network ON form_sends(network_digest, sent_at);
CREATE INDEX IF NOT EXISTS form_sends_form ON form_sends(form, sent_at);
CREATE INDEX IF NOT EXISTS form_sends_time ON form_sends(sent_at);
