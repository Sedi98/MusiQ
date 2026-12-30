# MusiQ

Offline music player (Rust, cpui). Everything in this repository is in English: comments, docs and the source UI text (`crates/musiq-app/locales/en.ftl`); the other 20 `.ftl` files are its translations.

## Commands

```sh
cargo run --release -p musiq-app
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo test -p musiq-core <name>    # single test
```

Packaging lives in `packaging/` and `.github/workflows/release.yml`; Linux system dependencies are in `TECH.md`.

## Layout

- `crates/musiq-core`: audio, library, queue. **Must not depend on cpui.**
- `crates/musiq-app`: cpui UI, souvlaki, `main` (binary `musiq`).
- Only the controller changes state: the UI sends a `Command` and receives an `Event`. No `Mutex`-shared player state between threads.

## Easy-to-miss rules

- The audio callback must not allocate, deallocate, lock, do I/O or log.
- `cpui` and `cpui-desktop` are pinned to the same version (`=0.4.3`).
- cpui `ui` may run twice per frame and does not run while minimized: media keys must not depend on the UI thread.
- A change to the panel layout also needs a change in `view/backdrop.rs`.
- UI text never goes into the code: add it to every `locales/*.ftl` and look it up with `i18n::t` / `tr!`.
- Sorting follows the Azerbaijani alphabet (`collate.rs`); this is deliberate.

## Docs

- `ARCHITECTURE.md`: structure, threads, audio path
- `TECH.md`: technology choices, measurements
- `DESIGN.md`, `docs/pages.md`: look and pages (`docs/mockup.html` is outdated)
- `tasks/todo.md`: tasks; `tasks/lessons.md`: lessons (read at the start of a session)

## Releasing

Bump `version` in `Cargo.toml`, add the `CHANGELOG.md` section and the metainfo `<release>`, then push a `v*` tag.

## Git

- **Never** add `Co-Authored-By: Claude` or any other Claude/AI attribution (such as "Generated with Claude Code") to commits or PRs.
