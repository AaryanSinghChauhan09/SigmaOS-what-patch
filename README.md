# SigmaOS-what-patch

`what-patch`-compatible Debian patch-system detector, implemented in Rust as
a SigmaOS component. It walks up from the current directory to the nearest
`debian/rules`, then reports the patch system in use (`quilt`, `cdbs`, `dbs`,
`dpatch`, `diff splash`, `patchless?`, or `unknown patch system`).

## Behavior

Byte-identical to the reference implementation across the detection matrix:

- `debian/source/format` containing `quilt` → `quilt`
- `debian/rules` and its `include`d `.mk` files scanned in order for
  `patchsys.mk` → `cdbs`, `quilt` → `quilt`, `dbs-build.mk` → `dbs`,
  `dpatch` → `dpatch`, `*.diff` → `diff splash`
- Lines starting with `#` are ignored; `include` lines containing `$( are
  skipped, matching the reference shell pipeline
- Missing include files produce per-pattern `grep:` diagnostics on stderr
- No `debian/rules` found → `Can't find debian/rules.` (exit 1)
- `-v` enables verbose suffixes and lists files modified outside `debian/`
  via `lsdiff`/`dpkg-parsechangelog`

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later

## What's next

- Declared next milestone: none
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
