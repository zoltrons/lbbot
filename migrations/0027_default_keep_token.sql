-- With hardened TOKEN_V3 encryption (per-token salt + live raw Discord ID key derivation + AAD),
-- keeping the encrypted token is the default for new logins; deleting after import remains optional.
ALTER TABLE users ALTER COLUMN keep_token SET DEFAULT true;
