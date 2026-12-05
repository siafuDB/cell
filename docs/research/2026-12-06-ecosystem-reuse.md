# Ecosystem reuse assessment — 2026-12-06

Status: repository inventory and README evidence only; not a source audit or dependency approval. Refs #33, #38–42.

| Repository | Candidate role | Evidence / gap |
|---|---|---|
| bundu-labs/age-hybrid | Encryption | Rust hybrid ML-KEM-768 + X25519, documented 0.2.4, MSRV 1.88 vs Cell 1.85; no signatures or human crypto audit. Validate interoperability and threat model before sensitive use. |
| bundu-labs/age-hybrid-history | Provenance | Earlier nyuchi-age-hybrid naming; not preferred dependency. |
| bundu-labs/erebor | Key custody patterns | Multi-recipient vault, rekey, OS key stores, atomic encrypted writes; assess reusable library boundaries, not automatic family access. |
| bundu-labs/durin | Infrastructure secrets | Rust broker, mTLS and policy; first phase, not deployed. Not personal identity authority. |
| bundu-labs/honeycomb | Distributed runtime | README specifies wasmCloud/Rust/Wasmtime and relay; verify actual implementation. |
| bundu-labs/honeycomb-deploy | Operations | NATS, lattice, wadm and node setup; deployment not verified. |
| siafuDB/siafudb | Graph persistence | README 0.4.0 pre-release, GrafeoDB 0.6.2 fork, encrypted browser persistence, sync v0; stale pod and Web3 language. |
| siafuDB/siafudb-gsp | Sync | Extracted sync code; engine-independent signed wire crate planned, untrusted relay. Validate lifecycle/deletion and offline semantics. |
| siafuDB/siafudb-kuzu | External interoperability | C++ fork, not core Rust dependency; README master vs actual main. |

Before adopting: inspect source, manifests, releases, CI, issues, security reviews, licensing, MSRV and API boundaries; build Rust conformance prototypes. Cell remains independently portable and verifiable; do not duplicate existing infrastructure or assume any integration is shipped. No ARC repository identified in either org. Private repository references disclose only project names and general roles; review public documentation exposure before merge.
