//! Synthetic preview tests, no production identities or private fixtures.

use ml_dsa::{MlDsa65, signature::Keypair};
use serde_json::json;
use siafudb_cell::{hybrid, keys, seal};

#[test]
fn both_trusted_signatures_and_scope_are_required() {
    let (ed, ed_pub) = keys().unwrap();
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).unwrap();
    let pq = ml_dsa::SigningKey::<MlDsa65>::from_seed(&ml_dsa::Seed::from(seed));
    let pq_pub = pq.verifying_key().encode();
    let record = json!({"@id": "urn:cell:synthetic", "cell:version": 1, "name": "test"});
    let authority = hybrid::Authority {
        record_id: "urn:cell:synthetic",
        epoch: 1,
        ed25519: &ed_pub,
        ml_dsa_65: pq_pub.as_slice(),
    };
    let mut unsafe_record = record.clone();
    unsafe_record["unsafeInteger"] = json!(9_007_199_254_740_993u64);
    assert!(hybrid::seal(&unsafe_record, authority.record_id, 1, &ed, &pq).is_none());
    let signed = hybrid::seal(&record, authority.record_id, authority.epoch, &ed, &pq).unwrap();
    assert!(hybrid::verify(&signed, &authority));
    assert!(!hybrid::verify(&seal(&record, &ed), &authority));
    assert!(hybrid::seal(&record, "urn:cell:other", 1, &ed, &pq).is_none());
    assert!(hybrid::seal(&record, authority.record_id, 0, &ed, &pq).is_none());
    assert!(!hybrid::verify(
        &signed,
        &hybrid::Authority {
            epoch: 2,
            ..authority
        }
    ));
    assert!(!hybrid::verify(
        &signed,
        &hybrid::Authority {
            record_id: "urn:cell:other",
            ..authority
        }
    ));
    let (_, wrong_ed) = keys().unwrap();
    assert!(!hybrid::verify(
        &signed,
        &hybrid::Authority {
            ed25519: &wrong_ed,
            ..authority
        }
    ));
    let mut other_seed = [0u8; 32];
    getrandom::fill(&mut other_seed).unwrap();
    let other_pq = ml_dsa::SigningKey::<MlDsa65>::from_seed(&ml_dsa::Seed::from(other_seed));
    let other_pub = other_pq.verifying_key().encode();
    assert!(!hybrid::verify(
        &signed,
        &hybrid::Authority {
            ml_dsa_65: other_pub.as_slice(),
            ..authority
        }
    ));
    for field in ["ed25519", "mlDsa65", "epoch", "cryptosuite", "type"] {
        let mut changed = signed.clone();
        changed["proof"].as_object_mut().unwrap().remove(field);
        assert!(!hybrid::verify(&changed, &authority), "missing {field}");
        let mut changed = signed.clone();
        changed["proof"][field] = json!("invalid");
        assert!(!hybrid::verify(&changed, &authority), "invalid {field}");
    }
    let mut changed = signed.clone();
    changed["name"] = json!("tampered");
    assert!(!hybrid::verify(&changed, &authority));
    changed["cell:hash"] = json!(siafudb_cell::hash(&changed));
    assert!(!hybrid::verify(&changed, &authority));
}
