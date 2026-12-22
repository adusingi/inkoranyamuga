-- Sign-in, kit 0.3.0: the migration of passwordless-auth
-- (passwordless_auth::sql::MIGRATION_0_3), unchanged after these lines.
-- tests/schema.rs keeps it equal to the crate. It adds the keyed digest of
-- the network of a client to each send, for the daily limit per network.
-- Old rows get NULL and count for no network. Apply it before the Worker
-- of 0.3.0 serves requests (docs/RUNBOOK-CLOUDFLARE.md).

ALTER TABLE passwordless_sends ADD COLUMN network_digest BLOB
    CHECK(network_digest IS NULL OR length(network_digest) = 32);
CREATE INDEX IF NOT EXISTS passwordless_sends_network
    ON passwordless_sends(app, network_digest, sent_at);
