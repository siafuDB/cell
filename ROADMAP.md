# Cell engineering roadmap

Effective direction: 2026-12-06. Owner decisions are recorded in [architecture baseline](docs/architecture/2026-12-06-cell.md). Tracker: #33. Existing SPEC.md and validator describe the legacy prototype until separately revised; do not extend its obsolete assumptions.

| Phase | Issues | Exit gate |
| --- | --- | --- |
| 0 — Architecture and documentation | #34 #42 | Approved entity model, vocabulary, migration and spec proposal |
| 1 — Integrity and lifecycle | #35 #36 #38 | Rust invariants, threat model, proof policy, deterministic tests |
| 2 — Memory | #37 | Privacy and consent review, no identifying publication |
| 3 — Persistence | #39 | File/database equivalence, offline recovery, deletion tests |
| 4 — Honeycomb | #40 | Authorised replication, reconciliation, privacy and deletion contract |
| 5 — Conformance and release | #41 | CI, fuzzing, coverage, interoperability, manual owner release |

Integrity fixes may proceed in parallel where compatible with the new model. No release or migration is assumed. Update this roadmap and issue links as evidence changes. See [decision log](docs/decisions/README.md), [research](docs/research/README.md), [threat model](THREAT-MODEL.md).

## Phase 0 reuse gate

Review [ecosystem reuse assessment](docs/research/2026-12-06-ecosystem-reuse.md) before selecting dependencies or implementing storage, encryption or sync. Record source-level findings and compatibility tests in #38–40; coordinate terminology migration in #42. No dependency is approved by this inventory.

Review [open architecture research](docs/research/2026-12-06-open-architecture.md) alongside internal reuse. Compare external standards and libraries on security, deletion semantics, portability, maintenance and conformance before selecting dependencies. Source-level review and executable validation remain required.

## Owner-directed Rust baseline — 2026-12-06

Minimum supported Rust version is 1.100 or newer, superseding 1.85. Target Rust 2024 edition. Qualify dependencies against this floor and test MSRV and latest stable when available. Do not break required CI by selecting an unavailable compiler; track manifest/toolchain migration separately. This policy supersedes older MSRV recommendations in research records.

## Port-first execution — owner direction 2026-12-06

Rust 1.100.0 released Nov 12; 1.100.1 Nov 27 (https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/). Use patched stable for development, test declared 1.100 floor. #45 coordinates ecosystem migration. Port existing parser, canonicalisation, proof and CLI incrementally into complete entity-centric Cell; retain legacy fixtures. Fix P0 integrity and lifecycle defects during port, with regression tests; no production Memory publication before privacy gates. Evaluate DropGuard for transactional staging, Allocator for bounded allocation, never type for infallible APIs, Cargo unused dependency lint and publish-age cooldown. No unsafe relaxation. Merge only green checks.

## Post-quantum distributed ecosystem — owner direction 2026-12-06

Retire Web3 as an ecosystem descriptor. Cell, SiafuDB, GSP, Honeycomb and sibling research projects target post-quantum distributed infrastructure, local-first sovereignty and cryptographic integrity. No blockchain or token dependency is required. Distinguish architectural requirements from verified deployed capabilities; qualify hybrid encryption, signatures, key migration and downgrade resistance. Historical references and actual interoperability adapter identifiers may remain where technically necessary. Refs #38, #40, #46.

### Beyond Web3 — owner positioning

Building for a world beyond Web3. This is an ecosystem positioning statement, not a new numbered web generation or a protocol name. Engineering targets sovereign, local-first, post-quantum distributed infrastructure and generational knowledge, grounded in Ubuntu. Do not describe existing unqualified cryptographic implementations as fully post-quantum. Coordinate canonical adoption with bundu-labs/bundu-standards#186.
