# Ecosystem reuse assessment — 2026-12-06

Status: repository inventory and README evidence only; not a source audit or dependency approval. Refs #33, #38–42.

| Repository | Candidate role | Evidence / gap |
| --- | --- | --- |
| bundu-labs/age-hybrid | Encryption | Rust hybrid ML-KEM-768 + X25519, documented 0.2.4, MSRV 1.88 vs Cell 1.85; no signatures or human crypto audit. Validate interoperability and threat model before sensitive use. |
| siafuDB/siafudb | Graph persistence | README 0.4.0 pre-release, GrafeoDB 0.6.2 fork, encrypted browser persistence, sync v0; stale pod and Web3 language. |
| siafuDB/siafudb-gsp | Sync | Extracted sync code; engine-independent signed wire crate planned, untrusted relay. Validate lifecycle/deletion and offline semantics. |
| siafuDB/siafudb-kuzu | External interoperability | C++ fork, not core Rust dependency; README master vs actual main. |

Before adopting: inspect source, manifests, releases, CI, issues, security reviews, licensing, MSRV and API boundaries; build Rust conformance prototypes. Cell remains independently portable and verifiable; do not duplicate existing infrastructure or assume any integration is shipped. No ARC repository identified in either org. Non-public infrastructure is deliberately omitted from this public record.
