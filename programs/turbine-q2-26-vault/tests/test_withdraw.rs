mod common;

use {common::*, solana_signer::Signer};

const DEPOSIT_AMOUNT: u64 = 500_000_000; // 0.5 SOL
const WITHDRAW_AMOUNT: u64 = 200_000_000; // 0.2 SOL

// Ask LiteSVM for the true rent-exempt minimum for our vault (9 bytes: 8 discriminator + 1 bump)
fn rent_min(svm: &litesvm::LiteSVM) -> u64 {
    svm.minimum_balance_for_rent_exemption(8 + 1)
}

#[test]
fn test_withdraw_succeeds() {
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);

    let vault_before = svm.get_account(&vault_pda).unwrap().lamports;
    let signer_before = svm.get_account(&payer.pubkey()).unwrap().lamports;

    withdraw_vault(&mut svm, &payer, WITHDRAW_AMOUNT);

    let vault_after = svm.get_account(&vault_pda).unwrap().lamports;
    let signer_after = svm.get_account(&payer.pubkey()).unwrap().lamports;

    assert_eq!(
        vault_after,
        vault_before - WITHDRAW_AMOUNT,
        "Vault should decrease by exactly the withdrawn amount"
    );
    // Signer receives the withdraw minus a small tx fee
    assert!(
        signer_after >= signer_before + WITHDRAW_AMOUNT - 10_000,
        "Signer should receive approximately the withdrawn amount"
    );
}

#[test]
fn test_withdraw_preserves_rent_reserve() {
    // The guard: vault_lamports.saturating_sub(rent_min) >= amount.
    // Requesting more than the deposited portion must fail.
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);

    let vault_lamports = svm.get_account(&vault_pda).unwrap().lamports;
    let rent = rent_min(&svm);
    let greedy_amount = vault_lamports - rent + 1; // 1 lamport into rent reserve

    assert!(
        !try_send_ix(&mut svm, withdraw_ix(&payer, greedy_amount), &[&payer]),
        "Withdrawing into the rent reserve should fail"
    );

    // Vault balance must be unchanged
    assert_eq!(
        svm.get_account(&vault_pda).unwrap().lamports,
        vault_lamports,
        "Failed withdraw must not alter vault balance"
    );
}

#[test]
fn test_withdraw_full_deposited_amount() {
    // Withdraw exactly all deposited lamports — leaves only the rent reserve.
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);

    let vault_lamports = svm.get_account(&vault_pda).unwrap().lamports;
    let rent = rent_min(&svm);
    let max_withdrawable = vault_lamports - rent;

    withdraw_vault(&mut svm, &payer, max_withdrawable);

    let vault_after = svm.get_account(&vault_pda).unwrap().lamports;
    assert_eq!(
        vault_after, rent,
        "After full withdraw, vault should hold exactly the rent minimum"
    );
    assert!(
        svm.get_account(&vault_pda).is_some(),
        "Vault account must still exist after withdrawing all deposits"
    );
}

#[test]
fn test_partial_withdraw_then_withdraw_again() {
    let (mut svm, payer) = setup_svm();
    let vault_pda = initialize_vault(&mut svm, &payer);
    deposit_vault(&mut svm, &payer, DEPOSIT_AMOUNT);

    let rent = rent_min(&svm);
    let initial_vault = svm.get_account(&vault_pda).unwrap().lamports;

    withdraw_vault(&mut svm, &payer, WITHDRAW_AMOUNT);
    withdraw_vault(&mut svm, &payer, WITHDRAW_AMOUNT);

    let expected = initial_vault - 2 * WITHDRAW_AMOUNT;
    let actual = svm.get_account(&vault_pda).unwrap().lamports;

    assert_eq!(
        actual, expected,
        "Vault should reflect two sequential withdrawals"
    );
    assert!(actual >= rent, "Vault must still be above rent minimum");
}

#[test]
fn test_withdraw_fails_on_empty_vault() {
    // Vault holds only the rent reserve after initialize — no deposited lamports.
    // Any non-zero withdraw must fail.
    let (mut svm, payer) = setup_svm();
    initialize_vault(&mut svm, &payer);

    assert!(
        !try_send_ix(&mut svm, withdraw_ix(&payer, 1_000), &[&payer]),
        "Withdraw on a rent-only vault should fail"
    );
}
