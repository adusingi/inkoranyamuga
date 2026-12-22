INSERT INTO contact_sends (client_digest, network_digest, sent_at)
SELECT ?1, ?2, ?3
WHERE (SELECT count(*) FROM contact_sends WHERE client_digest = ?1 AND sent_at > ?3 - 86400) < ?4
AND (SELECT count(*) FROM contact_sends WHERE network_digest = ?2 AND sent_at > ?3 - 86400) < ?5
AND (SELECT count(*) FROM contact_sends WHERE sent_at > ?3 - 86400) < ?6
RETURNING sent_at
