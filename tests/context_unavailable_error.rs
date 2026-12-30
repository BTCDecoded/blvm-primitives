use blvm_primitives::error::ConsensusError;

#[test]
fn context_unavailable_is_its_own_variant() {
    let err = ConsensusError::ContextUnavailable("no header at height 7".into());
    assert_eq!(
        err.to_string(),
        "Validation context unavailable: no header at height 7"
    );
    assert_ne!(
        err,
        ConsensusError::BlockValidation("no header at height 7".into())
    );
}
