# Rustiny dev lifecycle — thin wrapper over tools/dev (pure Rust,
# cross-platform: Mac/Linux/Windows, PowerShell/CMD/Git Bash all fine).
# Manager: cargo run -p rustiny-dev -- <cmd>. Without just, run that
# command directly from the repo root instead.

# Windows: run recipes in PowerShell so Git Bash is NOT required.
set windows-shell := ["powershell.exe", "-NoLogo", "-Command"]

dev:
    cargo run -q -p rustiny-dev -- run

dev-bg:
    cargo run -q -p rustiny-dev -- background

dev-status:
    cargo run -q -p rustiny-dev -- status

dev-logs:
    cargo run -q -p rustiny-dev -- logs

dev-stop:
    cargo run -q -p rustiny-dev -- stop

dev-restart: dev-stop dev-bg

dev-reset:
    cargo run -q -p rustiny-dev -- reset

smoke:
    cargo run -q -p rustiny-dev -- smoke

test:
    cargo test --workspace
    cargo clippy --workspace --all-targets --tests -- -D warnings

build:
    bun run client:build
    cargo build --release

client:
    bun run client:build

client-check:
    bun run client:check

css:
    bun run client:build

# Database migrations: new creates paired reversible SQL files and registers
# them in src/db.rs. Up/down run the embedded migration runner without serving HTTP.
db-new name:
    cargo run -q -p rustiny-dev -- migrate new {{name}}

db-up:
    cargo run -q -p rustiny-dev -- migrate up

db-down:
    cargo run -q -p rustiny-dev -- migrate down

db-rollback: db-down

db-status:
    cargo run -q -p rustiny-dev -- migrate status
