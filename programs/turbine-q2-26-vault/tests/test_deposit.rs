mod common;

use {common::*, solana_signer::Signer};

const DEPOSIT_AMOUNT: u64 = 100_000_000; // 0.1 SOL — well above rent minimum

#[test]
fn test_deposit_increases_vault_balance() {
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);

    let before = svm.get_account(&vault_pda).unwrap().lamports;
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);
    let after = svm.get_account(&vault_pda).unwrap().lamports;

    assert_eq!(
        after,
        before + DEPOSIT_AMOUNT,
        "Vault balance should increase by exactly the deposit amount"
    );
}

#[test]
fn test_deposit_decreases_signer_balance() {
    let (mut svm, payer) = setup_svm();
    initialize_vault(&mut svm, &payer);

    let before = svm.get_account(&payer.pubkey()).unwrap().lamports;
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);
    let after = svm.get_account(&payer.pubkey()).unwrap().lamports;

    // Signer pays deposit + tx fee; check it went down by at least the deposit
    assert!(
        after <= before - DEPOSIT_AMOUNT,
        "Signer balance should decrease by at least the deposit amount"
    );
}

#[test]
fn test_multiple_deposits_accumulate() {
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);

    let before = svm.get_account(&vault_pda).unwrap().lamports;
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);
    let after = svm.get_account(&vault_pda).unwrap().lamports;

    assert_eq!(
        after,
        before + 2 * DEPOSIT_AMOUNT,
        "Two deposits should accumulate in the vault"
    );
}

#[test]
fn test_deposit_fails_below_rent_minimum() {
    // require_gt!(amount, Rent::minimum_balance(0)) — dust amounts must be rejected
    let (mut svm, payer) = setup_svm();
    initialize_vault(&mut svm, &payer);

    let dust: u64 = 1; // 1 lamport — way below the minimum
    assert!(
        !try_send_ix(&mut svm, deposit_ix(&payer, dust), &[&payer]),
        "Deposit below rent minimum should fail"
    );
}
