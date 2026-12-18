# Richi Remote Lock API

## Initialization
Install Rust toolchain (requires [rustup](https://rustup.rs)):
```sh
rustup install
```

## Development
Compile without building binaries:
```sh
cargo check
```

Format code:
```sh
cargo fmt
```

Fix lint issues:
```sh
cargo clippy --fix --allow-dirty --allow-staged --all-targets
```

Lint:
```sh
cargo clippy --all-targets -- -D warnings
```

Run tests:
```sh
cargo test
```

Run the API with the variables from the root `.env` (skip `set -a …` if [direnv](https://direnv.net) is allowed in the repository root):
```sh
set -a; source ../.env; set +a
docker compose up -d mqtt-broker
cargo run
```
