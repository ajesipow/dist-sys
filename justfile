all: format check
ci: _add-target format check

[private]
alias a := all
[private]
alias c := check
[private]
alias f := format

# Adds the target for CI
_add-target:
	rustup target add aarch64-unknown-linux-gnu

# Run clippy and formatter
check: _c-clippy _c-fmt

_c-clippy:
	cargo clippy -j4 --all-targets -- -D warnings

_c-fmt: update-nightly-fmt
	cargo +nightly-2025-08-18 fmt --all -- --check

_c-fix:
    cargo fix --workspace

# Format the code
format: update-nightly-fmt
	cargo +nightly-2025-08-18 fmt --all

clean:
  cargo clean

build:
  cargo build

test-echo: build
    ./maelstrom/maelstrom test -w echo --bin ./target/debug/dist-sys --node-count 1 --time-limit 5

test-broadcast-3a: build
    ./maelstrom/maelstrom test -w broadcast --bin ./target/debug/dist-sys --node-count 1 --time-limit 20 --rate 10

test-broadcast-3b: build
    ./maelstrom/maelstrom test -w broadcast --bin ./target/debug/dist-sys --node-count 5 --time-limit 20 --rate 10

test-broadcast-3c: build
    ./maelstrom/maelstrom test -w broadcast --bin ./target/debug/dist-sys --node-count 5 --time-limit 20 --rate 10 --nemesis partition

test-broadcast-3d: build
    ./maelstrom/maelstrom test -w broadcast --bin ./target/debug/dist-sys --node-count 25 --time-limit 20 --rate 100 --latency 100

test-broadcast-3d-correct: build
    ./maelstrom/maelstrom test -w broadcast --bin ./target/debug/dist-sys --node-count 25 --time-limit 20 --rate 100 --latency 100 --nemesis partition

test-broadcast-3e: build
    ./maelstrom/maelstrom test -w broadcast --bin ./target/debug/dist-sys --node-count 25 --time-limit 20 --rate 100 --latency 100

test: test-echo test-broadcast-3a test-broadcast-3b test-broadcast-3c

# Installs/updates the nightly rustfmt installation
update-nightly-fmt:
	rustup toolchain install --profile minimal nightly-2025-08-18 --no-self-update
	rustup component add rustfmt --toolchain nightly-2025-08-18
