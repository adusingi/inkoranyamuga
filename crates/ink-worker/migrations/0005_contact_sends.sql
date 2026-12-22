-- The daily limit of the contact form (src/account/contact_limit.rs): one
-- row for each message that passed the limit, before its send. Only keyed
-- digests (HMAC of the sign-in master key) of the client (an IPv6 /64 or
-- an IPv4 address) and of its network (an IPv6 /48 or the IPv4 address),
-- never an address, a name or a message. The nightly cron deletes rows
-- older than one day. Each count of the limit has its own index, also
-- without statistics (scripts/contact_limit_test.py checks the plan).
CREATE TABLE IF NOT EXISTS contact_sends (
    client_digest BLOB NOT NULL
        CHECK(typeof(client_digest) = 'blob' AND length(client_digest) = 32),
    network_digest BLOB NOT NULL
        CHECK(typeof(network_digest) = 'blob' AND length(network_digest) = 32),
    sent_at INTEGER NOT NULL CHECK(typeof(sent_at) = 'integer')
);
CREATE INDEX IF NOT EXISTS contact_sends_client ON contact_sends(client_digest, sent_at);
CREATE INDEX IF NOT EXISTS contact_sends_network ON contact_sends(network_digest, sent_at);
CREATE INDEX IF NOT EXISTS contact_sends_time ON contact_sends(sent_at);
