# Open architecture research — 2026-12-06

Status: targeted static source review and external specification comparison; not a full security audit or dependency approval. #34–41. Public sources only.

## Verified source findings

- age-hybrid Cargo.toml and src/{lib,strict,stream}.rs: 0.2.4, Rust 1.88, hybrid-only typed encryptor; decrypt denies known classical stanzas, exclusive mode rejects all other stanzas including grease. Stage decrypted output until EOF authentication and full validation; test truncation, tampering, resource bounds and Go interoperability. No human audit; no signatures.
- siafudb-gsp Cargo.toml and crates/{gsp-wire,gsp-sync}/src/lib.rs: three crates including relay, Rust 1.99 declared. Wire is engine-independent deterministic CBOR, content hashes, audience-bound Ed25519/ML-DSA signatures, key logs and per-author chains; unaudited. Sync is sans-IO with caller clock and entropy, bounded pending ops, rollback detection; graph mutations and node deletion are incompatible with direct Cell record semantics. deps are metadata not application gates. Cell must enforce authority and lifecycle separately. Test stale replica resurrection, concurrent reclaim/archive/delete and unknown algorithms.
- siafudb Cargo.toml pins gsp-wire/gsp-sync to 5455b11f86ddcf27c4bc4b618176a20578b4b726 with ML-DSA disabled by default. Core exports fragment, identity, changelog and engine APIs. README and workspace comments lag actual extraction. Verify adapter and pinned revision before reuse. Graph is derived index, not sole source of truth (proposal).
- Cell declared Rust 1.85 conflicts with age-hybrid 1.88 and GSP 1.99. Establish shared toolchain policy and actual compiler matrix before dependency adoption.

## External standards and projects

- <https://ocfl.io/1.1/spec/> and <https://ocfl.io/1.1.0/implementation-notes/:> immutable version directories, inventories, fixity and portable reconstruction. Particularly relevant: selective purge by replacement object and whole-object deletion; assess legal and identity implications, not automatic adoption.
- <https://willowprotocol.org/specs/index.html> and <https://willowprotocol.org/more/willow_compared/:> capability delegation, private partial sync, prefix pruning and offline transfer. Compare with GSP; no guarantee of erasure from uncontrolled replicas.
- <https://www.w3.org/TR/2025/REC-vc-data-integrity-20250515/:> external attestations and exact cryptosuite conformance; do not label custom signatures as standard suites. Separate identity proof from authority and liveliness.
- Further candidates (not yet reviewed): RFC 8949 CBOR, RFC 8785 JCS, COSE, WebAuthn, Iroh, Automerge, Loro, redb, SQLite, BagIt, PREMIS, GEDCOM 7, FHIR, W3C PROV, OpenDP, NIST de-identification guidance. Evaluate licensing, maintenance, audits, portability, memory/bandwidth and test vectors.

## Proposed architecture experiments

1. Compare canonical JSON and deterministic CBOR with exact integer/decimal semantics and semantic export; no format switch without ADR.
2. Signed immutable domain records with stable cell identity, private content hashes and derived indexes; test cross-cell link privacy.
3. Lifecycle state machine with injected calendar clock, evidence policy and deterministic conflict handling; no inactivity-as-death.
4. Whole-cell encrypted storage, independently authorised key rotation and deletion; no public content-addressed replication of private records.
5. Archive preservation and separate Memory publication pipeline; test linkage and reidentification, including living relatives. No public raw metadata by default.

## Acceptance gates

Pin source revisions, review full relevant code and transitive dependencies, run fmt/clippy/test, fuzz and interoperability fixtures, verify CI/release evidence, benchmark low-resource targets, document threat model and independent human crypto review requirements. No tests executed in this review. No normative changes or release.
