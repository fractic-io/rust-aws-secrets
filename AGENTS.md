# fractic-aws-secrets

Fetching an AWS Secrets Manager secret and selecting keys of its JSON object
(plain and structured values), for `fractic-context` and the CLIs.

- `src/hdr/mod.rs` is the public interface: it lists every name a client can
  import, and `lib.rs` re-exports it at the crate root. Code can move behind
  it freely; a name added, renamed or removed there changes the interface.
- `README.md` is also the crate's rustdoc front page, and its examples run
  as doctests.
- No context view: this crate is what `define_ctx!` uses to load secrets. The
  code that macro generates calls `SecretsUtil::new` and `load_secrets` and
  names the hidden `fractic_aws_secrets::serde_json` re-export, so a change
  to any of the three breaks every context that declares secrets.
