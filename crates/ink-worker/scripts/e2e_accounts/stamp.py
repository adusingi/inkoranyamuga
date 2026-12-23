"""Makes an authentic stamp of the message form at a given time.

    python3 -I stamp.py MASTER_KEY_HEX FORM ISSUED_AT

The rule of the kit crate `forms` (v0.4.0, src/keys.rs and src/stamp.rs):
the stamp key is HKDF-SHA256 (salt "forms.v1", info "form-stamp") of the
32-byte master key; the stamp is "1.<issued_at>.<nonce>.<mac>", with 16
random bytes of nonce and the HMAC-SHA256 over "forms/stamp/v1\\0", the
form name with its length (8 bytes, big-endian), the time (8 bytes,
big-endian) and the nonce. scripts/e2e-accounts.sh uses it for the one
layer that it cannot reach by waiting: a page older than 24 hours. A stamp
that this script makes and the Worker accepts also proves the rule.
"""
import hashlib
import hmac
import os
import struct
import sys

master, form, issued_at = bytes.fromhex(sys.argv[1]), sys.argv[2].encode(), int(sys.argv[3])
prk = hmac.new(b"forms.v1", master, hashlib.sha256).digest()
key = hmac.new(prk, b"form-stamp" + b"\x01", hashlib.sha256).digest()
nonce = os.urandom(16)
mac = hmac.new(key, b"forms/stamp/v1\x00" + struct.pack(">Q", len(form)) + form
               + struct.pack(">q", issued_at) + nonce, hashlib.sha256).hexdigest()
print(f"1.{issued_at}.{nonce.hex()}.{mac}")
