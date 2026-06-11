use jekko_core::{identity, validate_identity};

#[test]
fn public_identity_contract_is_stable() {
    validate_identity().expect("identity validates");
    let (repo, role, profile) = identity();
    assert_eq!(repo, "jekko-core");
    assert_eq!(role, "core");
    assert_eq!(profile, "rust-core");
}
