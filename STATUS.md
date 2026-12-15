# STATUS — SigmaOS-what-patch

- **State:** Implemented, verified, published.
- **Verification:** 34/34 differential cases byte-identical vs devscripts
  `what-patch`; `cargo test` 8/8; clippy `-D warnings` clean; `cargo fmt` clean.
- **Provides:** `what-patch`, `sigmaos-what-patch` (see COMPONENT.toml).
- **Depends on:** system `lsdiff`, `dpkg-parsechangelog` (verbose mode only).
- **Agent rules:** see AGENTS.md.
