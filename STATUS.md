# STATUS — SigmaOS-what-patch

- **State:** Implemented, verified, published.
- **Verification:** 34/34 differential cases byte-identical vs devscripts
  `what-patch`; `cargo test` 8/8; clippy `-D warnings` clean; `cargo fmt` clean.
- **Provides:** `what-patch`, `sigmaos-what-patch` (see COMPONENT.toml).
- **Depends on:** system `lsdiff`, `dpkg-parsechangelog` (verbose mode only).
- **Agent rules:** see AGENTS.md.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none
- **Test evidence:** cargo test
- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
