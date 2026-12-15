<div align="center">

<h1>phoenixcurl-types</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Pure `no_std` wire data models and `serde` codecs for Phoenix Perpetuals.**

Typed models for Phoenix Perpetuals's REST and WebSocket APIs with zero HTTP transport, I/O runtime, or cryptographic dependencies.

</div>

---

## What it is

`phoenixcurl-types` holds the pure Layer 0 wire data models for Phoenix Perpetuals: strongly-typed identifiers, closed and open enumerations, lossless base-10 decimals, Phoenix Eternal REST/WS models (markets, orderbooks, funding, candles, trader state, Flight builder codes, Ember vaults), and Solana wire primitives.

The crate uses `#![forbid(unsafe_code)]`, supports `no_std` with independent `alloc` and `std`
tiers, and contains no sockets, HTTP client, async runtime, or signing dependencies.

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## License

`phoenixcurl-types` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Fphoenixcurl-7F1D1D?style=flat-square&logo=github&logoColor=F87171&labelColor=1C0F0D
[crates-badge]: https://img.shields.io/crates/v/phoenixcurl-types?style=flat-square&logo=rust&logoColor=F87171&label=crates.io&labelColor=1C0F0D&color=DC2626
[docs-badge]: https://img.shields.io/docsrs/phoenixcurl-types?style=flat-square&logo=docsdotrs&logoColor=F87171&label=docs.rs&labelColor=1C0F0D&color=B91C1C
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/phoenixcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=F87171&label=ci&labelColor=1C0F0D
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/phoenixcurl?style=flat-square&logo=codecov&logoColor=EF4444&label=coverage&labelColor=1C0F0D
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-421E1A?style=flat-square&labelColor=1C0F0D

[github-url]: https://github.com/tidesift/phoenixcurl
[crates-url]: https://crates.io/crates/phoenixcurl-types
[docs-url]: https://docs.rs/phoenixcurl-types
[ci-url]: https://github.com/tidesift/phoenixcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/phoenixcurl
