//! Experimental record-integrity candidate, not a normative Cell format.
//! Both signatures cover the same domain-separated canonical transcript.
//! Callers must supply trusted keys and a previously authorized record/epoch.

use crate::{SigningKey, VerifyingKey, canonicalize, content, hash};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::{Signature, Signer as _};
use ml_dsa::MlDsa65;
use serde_json::{Value, json};

const SUITE: &str = "bundu-cell-hybrid-v1-preview";
const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// The record and epoch already authorized by a trusted caller. This is
/// not an identity lookup or an authorization decision.
pub struct Authority<'a> {
    /// Exact previously authorized record identifier.
    pub record_id: &'a str,
    /// Nonzero safe-integer key epoch.
    pub epoch: u64,
    /// Trusted classical verifying key.
    pub ed25519: &'a VerifyingKey,
    /// Trusted encoded FIPS 204 verifying key.
    pub ml_dsa_65: &'a [u8],
}

fn scope_matches(record: &Value, record_id: &str, epoch: u64) -> bool {
    !record_id.is_empty()
        && epoch > 0
        && epoch <= MAX_SAFE_INTEGER
        && record.get("@id").and_then(Value::as_str) == Some(record_id)
}

fn safe_numbers(value: &Value) -> bool {
    match value {
        Value::Number(n) => n.as_f64().is_some_and(|v| {
            v.is_finite() && (v.fract() != 0.0 || v.abs() <= MAX_SAFE_INTEGER as f64)
        }),
        Value::Array(items) => items.iter().all(safe_numbers),
        Value::Object(fields) => fields.values().all(safe_numbers),
        _ => true,
    }
}

fn transcript(unsigned: &Value, epoch: u64) -> String {
    canonicalize(&json!([SUITE, epoch, unsigned]))
}

/// Seal a draft record using both independent secret keys. Returns None
/// for invalid scope or signing failure. Does not persist or authorize
/// the record, derive identity, or replace a legacy proof in storage.
pub fn seal(
    record: &Value,
    record_id: &str,
    epoch: u64,
    ed: &SigningKey,
    pq: &ml_dsa::SigningKey<MlDsa65>,
) -> Option<Value> {
    if !scope_matches(record, record_id, epoch) {
        return None;
    }
    let mut unsigned = content(record);
    if !safe_numbers(&unsigned) {
        return None;
    }
    unsigned["cell:hash"] = Value::String(hash(record));
    let input = transcript(&unsigned, epoch);
    let ed = ed.sign(input.as_bytes()).to_bytes();
    let pq = pq
        .expanded_key()
        .sign_deterministic(input.as_bytes(), &[])
        .ok()?
        .encode();
    unsigned["proof"] = json!({
        "type": "BunduCellHybridProof",
        "cryptosuite": SUITE,
        "epoch": epoch,
        "ed25519": URL_SAFE_NO_PAD.encode(ed),
        "mlDsa65": URL_SAFE_NO_PAD.encode(pq)
    });
    Some(unsigned)
}

/// Verify the exact preview suite, trusted record identifier and key
/// epoch, content hash, and both signatures. Legacy or incomplete proofs
/// fail closed. This is not a W3C Data Integrity cryptosuite.
pub fn verify(record: &Value, authority: &Authority<'_>) -> bool {
    let Some(proof) = record.get("proof").and_then(Value::as_object) else {
        return false;
    };
    if !scope_matches(record, authority.record_id, authority.epoch)
        || !safe_numbers(record)
        || proof.len() != 5
        || proof.get("type").and_then(Value::as_str) != Some("BunduCellHybridProof")
        || proof.get("cryptosuite").and_then(Value::as_str) != Some(SUITE)
        || proof.get("epoch").and_then(Value::as_u64) != Some(authority.epoch)
        || record.get("cell:hash").and_then(Value::as_str) != Some(hash(record).as_str())
    {
        return false;
    }
    let Some(ed) = proof.get("ed25519").and_then(Value::as_str) else {
        return false;
    };
    let Some(pq) = proof.get("mlDsa65").and_then(Value::as_str) else {
        return false;
    };
    // Exact encoded sizes before decoding: Ed25519 is 64 bytes and
    // ML-DSA-65 (FIPS 204) is 3309 bytes.
    if ed.len() != 86 || pq.len() != 4412 {
        return false;
    }
    let Ok(ed) = URL_SAFE_NO_PAD.decode(ed) else {
        return false;
    };
    let Ok(pq) = URL_SAFE_NO_PAD.decode(pq) else {
        return false;
    };
    let Ok(ed) = Signature::from_slice(&ed) else {
        return false;
    };
    let Ok(pk) = ml_dsa::EncodedVerifyingKey::<MlDsa65>::try_from(authority.ml_dsa_65) else {
        return false;
    };
    let Ok(pq) = ml_dsa::EncodedSignature::<MlDsa65>::try_from(pq.as_slice()) else {
        return false;
    };
    let Some(pq) = ml_dsa::Signature::<MlDsa65>::decode(&pq) else {
        return false;
    };
    let mut unsigned = record.clone();
    let Some(obj) = unsigned.as_object_mut() else {
        return false;
    };
    obj.remove("proof");
    let input = transcript(&unsigned, authority.epoch);
    authority
        .ed25519
        .verify_strict(input.as_bytes(), &ed)
        .is_ok()
        && ml_dsa::VerifyingKey::<MlDsa65>::decode(&pk).verify_with_context(
            input.as_bytes(),
            &[],
            &pq,
        )
}
