mod common;

use {
    anchor_lang::prelude::AccountDeserialize,
    common::*,
    solana_signer::Signer,
    turbine_q2_26_vault::TurbineVault,
};

#[test]
fn test_initialize_succeeds() {
    let (mut svm, payer) = setup_svm();
    let program_id = turbine_q2_26_vault::id();

    let (vault_pda, expected_bump) = derive_vault_pda(&payer.pubkey());

    let vault_pda_result = initialize_vault(&mut svm, &payer);
    assert_eq!(vault_pda_result, vault_pda);

    // Vault account must exist and be owned by the program
    let vault_account = svm
        .get_account(&vault_pda)
        .expect("Vault account not found after initialize");
    assert_eq!(vault_account.owner, program_id, "Vault owner mismatch");

    // Stored bump must equal the canonical bump from find_program_address
    let vault = TurbineVault::try_deserialize(&mut vault_account.data.as_ref())
        .expect("Failed to deserialize TurbineVault");
    assert_eq!(
        vault.bump, expected_bump,
        "Stored bump {} != expected canonical bump {}",
        vault.bump, expected_bump
    );
}

#[test]
fn test_initialize_idempotent_fails() {
    // Anchor's `init` constraint must reject a second initialization of the same PDA.
    let (mut svm, payer) = setup_svm();

    // First call — must succeed
    assert!(
        try_send_ix(&mut svm, initialize_ix(&payer), &[&payer]),
        "First initialize should succeed"
    );

    // Second call — must fail
    assert!(
        !try_send_ix(&mut svm, initialize_ix(&payer), &[&payer]),
        "Second initialize should have failed"
    );
}
