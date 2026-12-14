# Cell threat model — initial research, 2026-12-06

Tracked by #35–40. Not a completed security assessment.

Assets: private cell records, keys, entity links, lifecycle evidence, archived cells, Memory and replicas. Trust boundaries: local device, shared device, database, Honeycomb peers, claimants and public open data.

Threats and required research: forged proofs or death claims; stale or malicious clocks; unauthorised recovery/deletion; replay and rollback; unsafe numeric canonicalisation; misleading cryptosuite labels and signer binding; mutable proof affecting rendering; compromised keys; offline conflicts; replica resurrection; backup retention; reidentification and third-party disclosure. Inactivity must never establish death. Archival does not automatically authorise public Memory. Whole-cell deletion cannot guarantee erasure of uncontrolled copies. Assess selective-erasure legal obligations.

Exit gate: documented adversaries, mitigations, residual risks and Rust conformance tests before security or privacy guarantees are advertised.
