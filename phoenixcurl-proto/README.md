<div align="center">

<h1>phoenixcurl-proto</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Transport-blind Sans-I/O protocol core for Phoenix Perpetuals.**

Typed Phoenix Eternal REST & Solana JSON-RPC operations, WebSocket session state machines, safe binary Solana account decoders, and zero-crypto JWT/transaction signing boundaries — no sockets, no async runtime, no system clock.

</div>

---

## What it is

`phoenixcurl-proto` is the transport-blind Sans-I/O protocol layer for Phoenix Perpetuals
(Phoenix Eternal on Solana). It owns no sockets, threads, async runtime, or system clock, allowing
callers to drive the exact same REST, Solana JSON-RPC, WebSocket, and account-decoding logic
across async/sync transports, WebAssembly, or deterministic offline tests.

Cryptographic primitives (Ed25519 signing, SHA-256 discriminant hashing, and PDA off-curve
derivation) are intentionally decoupled behind the `WalletChallengeSigner`, `TransactionSigner`,
and `AccessTokenSource` boundaries so the protocol core carries zero cryptographic dependencies
and `#![forbid(unsafe_code)]`.

## MSRV

MSRV: **1.95** (Edition 2024). The MSRV may be raised in a minor release.

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Phoenix or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Cryptocurrency and digital asset trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your RPC credentials, private keys, trading strategies, order execution, risk management, and compliance with Phoenix's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on devnet or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`phoenixcurl-proto` is under the terms of both the MIT license and the Apache License (Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Fphoenixcurl-7F1D1D?style=flat-square&logo=github&logoColor=F87171&labelColor=1C0F0D
[crates-badge]: https://img.shields.io/crates/v/phoenixcurl-proto?style=flat-square&logo=rust&logoColor=F87171&label=crates.io&labelColor=1C0F0D&color=DC2626
[docs-badge]: https://img.shields.io/docsrs/phoenixcurl-proto?style=flat-square&logo=docsdotrs&logoColor=F87171&label=docs.rs&labelColor=1C0F0D&color=B91C1C
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/phoenixcurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=F87171&label=ci&labelColor=1C0F0D
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/phoenixcurl?style=flat-square&logo=codecov&logoColor=EF4444&label=coverage&labelColor=1C0F0D
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-421E1A?style=flat-square&labelColor=1C0F0D

[github-url]: https://github.com/tidesift/phoenixcurl
[crates-url]: https://crates.io/crates/phoenixcurl-proto
[docs-url]: https://docs.rs/phoenixcurl-proto
[ci-url]: https://github.com/tidesift/phoenixcurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/phoenixcurl
