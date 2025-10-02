# ink-contract-starter

<!-- BADGES:START -->
[![CI](https://img.shields.io/github/actions/workflow/status/ex1234/ink-contract-starter/ci.yml?branch=main)](https://github.com/ex1234/ink-contract-starter/actions)
[![Release](https://img.shields.io/github/v/release/ex1234/=tag)](https://github.com/ex1234/ink-contract-starter/releases)
[![Stars](https://img.shields.io/github/stars/ex1234/ink-contract-starter)](https://github.com/ex1234/ink-contract-starter/stargazers)
[![License](https://img.shields.io/github/license/ex1234/ink-contract-starter)](https://github.com/ex1234/ink-contract-starter/blob/main/LICENSE)
[![Last commit](https://img.shields.io/github/last-commit/ex1234/ink-contract-starter)](https://github.com/ex1234/ink-contract-starter/commits)
[![Open issues](https://img.shields.io/github/issues/ex1234/ink-contract-starter)](https://github.com/ex1234/ink-contract-starter/issues)
<!-- BADGES:END -->

Minimal **Rust ink!** contract (Wasm for Polkadot/Substrate).

## Quickstart
`ash
rustup --version
cargo contract --version
cargo contract build
# install: https://use.ink/getting-started
`
"@

 = @"
name: CI
on: [push, pull_request]
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions-rs/toolchain@v1
        with:
          profile: minimal
          toolchain: stable
      - run: rustup target add wasm32-unknown-unknown
      - run: cargo install cargo-contract --locked
      - run: cargo contract build
