#!/usr/bin/env bash
# Set up a development machine for this repo. Safe to re-run: each step is
# skipped when the tool is already present at the expected version.
#
# Needs: rustup, and uv (https://docs.astral.sh/uv/) for installing pre-commit.
set -euo pipefail

CARGO_DENY_VERSION="0.22.1"
CARGO_LLVM_COV_VERSION="0.9.2"
TYPOS_VERSION="1.52.2"
PRE_COMMIT_VERSION="4.7.0"

cd "$(dirname "$0")/.."

info() { printf '==> %s\n' "$*"; }
die() { printf 'error: %s\n' "$*" >&2; exit 1; }

command -v rustup >/dev/null 2>&1 || die "rustup not found; install it from https://rustup.rs"
command -v uv >/dev/null 2>&1 || die "uv not found; install it from https://docs.astral.sh/uv/"

# 1. Rust toolchain and components pinned in rust-toolchain.toml.
info "Rust toolchain (rust-toolchain.toml)"
# `rustup toolchain install` with no argument installs the toolchain and
# components named in rust-toolchain.toml; it is a no-op when up to date.
rustup toolchain install

# 2. Cargo tools, pinned to exact versions.
# install_cargo_tool <crate> <version> <binary> <version-command...>
install_cargo_tool() {
    local crate="$1" version="$2" bin="$3"
    shift 3
    if command -v "$bin" >/dev/null 2>&1 && "$@" 2>/dev/null | grep -qF "$version"; then
        info "$crate $version already installed"
    else
        info "Installing $crate $version"
        cargo install --locked "$crate" --version "=$version"
    fi
}

install_cargo_tool cargo-deny "$CARGO_DENY_VERSION" cargo-deny cargo-deny --version
install_cargo_tool cargo-llvm-cov "$CARGO_LLVM_COV_VERSION" cargo-llvm-cov cargo llvm-cov --version
install_cargo_tool typos-cli "$TYPOS_VERSION" typos typos --version

# 3. pre-commit (Python), installed as an isolated uv tool.
if command -v pre-commit >/dev/null 2>&1 && pre-commit --version | grep -qF "$PRE_COMMIT_VERSION"; then
    info "pre-commit $PRE_COMMIT_VERSION already installed"
else
    info "Installing pre-commit $PRE_COMMIT_VERSION"
    uv tool install "pre-commit==$PRE_COMMIT_VERSION"
fi

# 4. Git hooks: pre-commit, commit-msg and pre-push (see .pre-commit-config.yaml).
info "Installing git hooks"
pre-commit install --install-hooks

info "Done."
