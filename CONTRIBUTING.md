# Contributing to MusiQ

Bug reports, ideas and pull requests are welcome.

## Before you start

- Check the [existing issues](https://github.com/Sedi98/MusiQ/issues) to avoid duplicates.
- For anything bigger than a small fix, open an issue first so we can agree on the approach.
- By contributing you agree that your work is released under the [MIT License](LICENSE).
- Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Setup

MusiQ builds on stable Rust (1.99 or newer); `rust-toolchain.toml` makes `rustup` pick it up.
On Linux, install the build dependencies first:

```sh
sudo apt-get install gcc pkg-config libasound2-dev libdbus-1-dev
```

```sh
git clone https://github.com/Sedi98/MusiQ.git
cd MusiQ
cargo run --release -p musiq-app
```

## Checks every PR must pass

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Guidelines

- MusiQ runs on Windows, macOS and Linux. Put platform-specific code behind `cfg`.
- `crates/musiq-core` must not depend on the UI toolkit.
- Only the controller changes player state: the UI sends a `Command` and receives an `Event`.
- The audio callback must not allocate, lock, do I/O or log.
- Read [ARCHITECTURE.md](ARCHITECTURE.md) and [`tasks/lessons.md`](tasks/lessons.md) before larger changes.
- Add a line to [CHANGELOG.md](CHANGELOG.md) under `Unreleased` for user-visible changes.

## Reporting bugs

Use the bug report form. Include your OS, the MusiQ version and steps to reproduce. For security
problems, see [SECURITY.md](SECURITY.md) instead.
