# Turbine Q2-26 Vault Program

A secure and robust Solana Anchor program implementing a user-owned SOL Vault. The contract allows signers to initialize their own dedicated vaults (as Program Derived Addresses), deposit native SOL/lamports, withdraw deposited funds while preserving the rent-exempt reserve, and close the vault to fully recover all rent-exempt lamports.

---

## Architecture & Instructions

The program is organized modularly under `src/instructions/` and exposes four core instructions:

1. **`initialize`**: Initializes a unique `TurbineVault` account (PDA) derived using the seeds `[b"turbine_vault", signer.key()]`. It stores the canonical bump in the account state for secure future reference.
2. **`deposit`**: Accepts an `amount` in lamports and transfers native SOL from the signer to the vault PDA.
3. **`withdraw`**: Withdraws a specified `amount` in lamports from the vault PDA back to the signer.
    * **Key Implementation Decision**: Since the Solana system program's transfer instruction rejects `from` accounts that carry non-zero data (with `Transfer: 'from' must not carry data`), the withdraw instruction performs direct lamport mutation (`sub_lamports` and `add_lamports`).
    * **Security Guard**: Protects the rent-exemption of the PDA by checking `vault.get_lamports().saturating_sub(rent_minimum) >= amount`, preventing the account from being garbage-collected during a standard withdrawal.
4. **`close`**: Uses Anchor's built-in `close = signer` constraint to securely close the vault account, zero its discriminator, and return all remaining lamports (including the rent-exempt reserve) back to the user.

---

## Program Structure

```
programs/turbine-q2-26-vault/src/
├── constants.rs      # Constants (unused template seeds)
├── error.rs          # Custom errors (InvalidAmount, InsufficientAmount)
├── lib.rs            # Program entry point and instruction dispatch
├── state.rs          # TurbineVault account state (storing the bump)
└── instructions/     # Individual instruction handlers
    ├── mod.rs
    ├── initialize.rs
    ├── deposit.rs
    ├── withdraw.rs
    └── close.rs
```

---

## Testing Suite (LiteSVM)

The project includes a robust integration test suite written in Rust using **LiteSVM**. LiteSVM enables fast, in-process, sandboxed transaction execution without requiring a local validator ledger.

### Setup & Helpers (`tests/common/mod.rs`)
To avoid code duplication, a shared testing module:
- Configures and spins up the `LiteSVM` environment.
- Automatically handles blockhash expiration (`svm.expire_blockhash()`) before transactions, avoiding duplicate transaction signature checks (`AlreadyProcessed` errors) during rapid back-to-back testing.
- Formulates and packages instructions for easy ingestion.

### Included Tests:
- **`test_initialize`**:
  - `test_initialize_succeeds`: Verifies the vault initializes correctly, records the correct PDA bump, and is owned by the program.
  - `test_initialize_idempotent_fails`: Assures that calling initialize twice on the same PDA fails as expected.
- **`test_deposit`**:
  - `test_deposit_increases_vault_balance`: Validates vault balance increases correctly.
  - `test_deposit_decreases_signer_balance`: Checks signer's balance goes down accordingly.
  - `test_multiple_deposits_accumulate`: Confirms multiple consecutive deposits work correctly.
  - `test_deposit_fails_below_rent_minimum`: Ensures dust deposits under the minimum required are rejected.
- **`test_withdraw`**:
  - `test_withdraw_succeeds`: Confirms successful withdrawal of deposited SOL.
  - `test_withdraw_preserves_rent_reserve`: Verifies users cannot withdraw the vault's rent-exempt reserve.
  - `test_withdraw_full_deposited_amount`: Confirms users can withdraw up to 100% of their deposited SOL, leaving exactly the rent-exempt minimum.
  - `test_partial_withdraw_then_withdraw_again`: Validates sequential partial withdrawals.
  - `test_withdraw_fails_on_empty_vault`: Rejects withdrawals when no deposits exist.
- **`test_close`**:
  - `test_close_removes_vault_account`: Confirms the vault account is fully removed from Solana's state database.
  - `test_close_returns_rent_to_signer`: Ensures the signer recovers their rent-exemption lamports.
  - `test_close_after_full_withdraw_succeeds`: Tests the standard deposit $\rightarrow$ withdraw all $\rightarrow$ close workflow.
  - `test_close_with_deposited_lamports_succeeds`: Ensures closing works even if the vault still has unwithdrawn funds, sweeping all lamports to the signer.
  - `test_reinitialize_after_close_succeeds`: Assures the closed PDA address can be successfully re-initialized.

---

## Running the Tests

To run the integration tests locally:

```bash
# Build the program first to generate the latest build artifact .so
anchor build

# Run the Cargo tests
cargo test
```

---

## Test Execution Screenshot

All 16 tests executed and passed successfully:

![Turbine Vault Tests](assets/turbine-vault-tests.png)
