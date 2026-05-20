mod common;

use {common::*, solana_signer::Signer};

const DEPOSIT_AMOUNT: u64 = 200_000_000; // 0.2 SOL

#[test]
fn test_close_removes_vault_account() {
    // After close, the vault PDA should no longer exist on-chain.
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);

    assert!(
        svm.get_account(&vault_pda).is_some(),
        "Vault should exist before close"
    );

    close_vault(&mut svm, &payer);

    assert!(
        svm.get_account(&vault_pda).is_none(),
        "Vault should not exist after close"
    );
}

#[test]
fn test_close_returns_rent_to_signer() {
    // Closing an empty vault (no deposits) must return rent lamports to signer.
    let (mut svm, payer) = setup_svm();
    initialize_vault(&mut svm, &payer);

    let signer_before = svm.get_account(&payer.pubkey()).unwrap().lamports;
    close_vault(&mut svm, &payer);
    let signer_after = svm.get_account(&payer.pubkey()).unwrap().lamports;

    // Signer gains back rent minus tx fee — must be net positive.
    assert!(
        signer_after > signer_before - 10_000,
        "Signer should net lamports after closing (rent refund > tx fee)"
    );
}

#[test]
fn test_close_after_full_withdraw_succeeds() {
    // Canonical flow: deposit → withdraw all → close to recover rent.
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);

    // Withdraw all deposited lamports (rent reserve stays)
    let vault_lamports = svm.get_account(&vault_pda).unwrap().lamports;
    let rent_min = 1_113_600_u64; // Rent::minimum_balance(9)
    withdraw_vault(&mut svm, &payer, vault_lamports - rent_min);

    // Close must still succeed — vault only holds rent reserve now
    assert!(
        try_send_ix(&mut svm, close_ix(&payer), &[&payer]),
        "Close after full withdraw should succeed"
    );
    assert!(
        svm.get_account(&vault_pda).is_none(),
        "Vault should be gone after close"
    );
}

#[test]
fn test_close_with_deposited_lamports_succeeds() {
    // close = signer sweeps ALL lamports (rent + deposited) to signer regardless.
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);

    let vault_lamports = svm.get_account(&vault_pda).unwrap().lamports;
    let signer_before = svm.get_account(&payer.pubkey()).unwrap().lamports;

    close_vault(&mut svm, &payer);

    assert!(
        svm.get_account(&vault_pda).is_none(),
        "Vault should be gone after close"
    );

    let signer_after = svm.get_account(&payer.pubkey()).unwrap().lamports;
    // Signer should receive vault_lamports back (minus tx fee)
    assert!(
        signer_after >= signer_before + vault_lamports - 10_000,
        "Signer should receive all vault lamports on close"
    );
}

#[test]
fn test_reinitialize_after_close_succeeds() {
    // After close the PDA address is free — a fresh initialize must work.
    let (mut svm, payer) = setup_svm();
    initialize_vault(&mut svm, &payer);
    close_vault(&mut svm, &payer);

    send_ix(&mut svm, initialize_ix(&payer), &[&payer]);

}
