# SigmaOS-rebuilderd

> Part of [SigmaOS](https://github.com/AaryanSinghChauhan09) — a modular, rolling-release operating system.

## Overview

rebuilderd port — distributed build orchestration.

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Interconnect

`tools-sigmaos.sh` provides install/uninstall/status/info for fleet
orchestration. See `COMPONENT.toml` for the machine-readable contract.

## License

GPL-3.0-or-later
