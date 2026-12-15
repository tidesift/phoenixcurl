<div align="center">

<h1>phoenixcurl</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**A Sans-I/O Phoenix Perpetuals API client family for Rust.**

Pure `no_std` wire data models, transport-blind Phoenix Eternal REST/WS & Solana account/instruction protocol cores, pluggable HTTP & WebSocket drivers, and an optional CLI.

</div>

---

## Introduction

`phoenixcurl` splits Phoenix Perpetuals's wire models and protocol logic from I/O using a flat three-crate Sans-I/O
workspace architecture covering Phoenix Eternal perpetuals (crypto, equities, commodities), Spline Liquidity, Flight builder codes, Ember vaults, and zero-solana-sdk Solana wire codecs:

| Crate | Role |
|-------|------|
| [`phoenixcurl`] | Umbrella facade re-exporting `phoenixcurl-types` and `phoenixcurl-proto`, plus future HTTP/WebSocket drivers and CLI |
| [`phoenixcurl-proto`] | Transport-blind Sans-I/O protocol core (Phoenix Eternal REST/WS codecs, Solana JSON-RPC & WS sessions, safe little-endian account decoders, and pure-Rust Solana transaction/PDA/Flight instruction builders) |
| [`phoenixcurl-types`] | Pure `no_std` wire data models and `serde` / `strict-serde` codecs for Phoenix Perpetuals's REST and WebSocket APIs |

## Status

**Pre-release (`0.0.1`).** Under active development; the public API may change before `1.0`.

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## License

`phoenixcurl` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`phoenixcurl`]: https://crates.io/crates/phoenixcurl
[`phoenixcurl-proto`]: https://crates.io/crates/phoenixcurl-proto
[`phoenixcurl-types`]: https://crates.io/crates/phoenixcurl-types
[github-badge]: https://img.shields.io/badge/github-tidesift%2Fphoenixcurl-7F1D1D?style=flat-square&logo=github&logoColor=F87171&labelColor=1C0F0D
[crates-badge]: https://img.shields.io/crates/v/phoenixcurl?style=flat-square&logo=rust&logoColor=F87171&label=crates.io&labelColor=1C0F0D&color=DC2626
[docs-badge]: https://img.shields.io/docsrs/phoenixcurl?style=flat-square&logo=docsdotrs&logoColor=F87171&label=docs.rs&labelColor=1C0F0D&color=B91C1C
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/phoenixcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=F87171&label=ci&labelColor=1C0F0D
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/phoenixcurl?style=flat-square&logo=codecov&logoColor=EF4444&label=coverage&labelColor=1C0F0D
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-421E1A?style=flat-square&labelColor=1C0F0D

[github-url]: https://github.com/tidesift/phoenixcurl
[crates-url]: https://crates.io/crates/phoenixcurl
[docs-url]: https://docs.rs/phoenixcurl
[ci-url]: https://github.com/tidesift/phoenixcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/phoenixcurl
