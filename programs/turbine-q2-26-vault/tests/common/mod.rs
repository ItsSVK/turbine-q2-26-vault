#![allow(dead_code)]

use {
    anchor_lang::{
        solana_program::{instruction::Instruction, pubkey::Pubkey, system_program},
        InstructionData, ToAccountMetas,
    },
    litesvm::LiteSVM,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
};

// Path is relative to this file: tests/common/mod.rs → ../../../../ = workspace root
const PROGRAM_BYTES: &[u8] =
    include_bytes!("../../../../target/deploy/turbine_q2_26_vault.so");

// ── Environment setup ────────────────────────────────────────────────────────

/// Create a fresh SVM with the program loaded and payer funded with 5 SOL.
pub fn setup_svm() -> (LiteSVM, Keypair) {
    let payer = Keypair::new();
    let mut svm = LiteSVM::new();
    svm.add_program(turbine_q2_26_vault::id(), PROGRAM_BYTES)
        .expect("Failed to load program .so");
    svm.airdrop(&payer.pubkey(), 5_000_000_000)
        .expect("Airdrop failed");
    (svm, payer)
}

/// Derive the vault PDA for `payer_pubkey`.
pub fn derive_vault_pda(payer_pubkey: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(
        &[b"turbine_vault", payer_pubkey.as_ref()],
        &turbine_q2_26_vault::id(),
    )
}

// ── Transaction helpers ──────────────────────────────────────────────────────

/// Send an instruction. Panics on failure — use this for setup steps.
/// Calls expire_blockhash() first so every call gets a unique blockhash and
/// avoids LiteSVM's AlreadyProcessed signature-deduplication check.
pub fn send_ix(svm: &mut LiteSVM, ix: Instruction, signers: &[&Keypair]) {
    svm.expire_blockhash();
    let payer_pubkey = signers[0].pubkey();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer_pubkey), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    svm.send_transaction(tx)
        .expect("Transaction failed unexpectedly");
}

/// Send an instruction and return whether it succeeded — use this in failure tests.
pub fn try_send_ix(svm: &mut LiteSVM, ix: Instruction, signers: &[&Keypair]) -> bool {
    svm.expire_blockhash();
    let payer_pubkey = signers[0].pubkey();
    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[ix], Some(&payer_pubkey), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), signers).unwrap();
    svm.send_transaction(tx).is_ok()
}

// ── Instruction builders ─────────────────────────────────────────────────────

pub fn initialize_ix(payer: &Keypair) -> Instruction {
    let (vault_pda, _) = derive_vault_pda(&payer.pubkey());
    Instruction {
        program_id: turbine_q2_26_vault::id(),
        accounts: turbine_q2_26_vault::accounts::Initialize {
            signer: payer.pubkey(),
            turbine_vault: vault_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: turbine_q2_26_vault::instruction::Initialize {}.data(),
    }
}

pub fn deposit_ix(payer: &Keypair, amount: u64) -> Instruction {
    let (vault_pda, _) = derive_vault_pda(&payer.pubkey());
    Instruction {
        program_id: turbine_q2_26_vault::id(),
        accounts: turbine_q2_26_vault::accounts::Deposit {
            signer: payer.pubkey(),
            turbine_vault: vault_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: turbine_q2_26_vault::instruction::Deposit { amount }.data(),
    }
}

pub fn withdraw_ix(payer: &Keypair, amount: u64) -> Instruction {
    let (vault_pda, _) = derive_vault_pda(&payer.pubkey());
    Instruction {
        program_id: turbine_q2_26_vault::id(),
        accounts: turbine_q2_26_vault::accounts::Withdraw {
            signer: payer.pubkey(),
            turbine_vault: vault_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: turbine_q2_26_vault::instruction::Withdraw { amount }.data(),
    }
}

pub fn close_ix(payer: &Keypair) -> Instruction {
    let (vault_pda, _) = derive_vault_pda(&payer.pubkey());
    Instruction {
        program_id: turbine_q2_26_vault::id(),
        accounts: turbine_q2_26_vault::accounts::Close {
            signer: payer.pubkey(),
            turbine_vault: vault_pda,
            system_program: system_program::ID,
        }
        .to_account_metas(None),
        data: turbine_q2_26_vault::instruction::Close {}.data(),
    }
}

// ── Must-succeed setup helpers ───────────────────────────────────────────────

/// Initialize the vault and return its PDA.
pub fn initialize_vault(svm: &mut LiteSVM, payer: &Keypair) -> Pubkey {
    send_ix(svm, initialize_ix(payer), &[payer]);
    derive_vault_pda(&payer.pubkey()).0
}

/// Deposit into the vault (panics on failure).
pub fn deposit_vault(svm: &mut LiteSVM, payer: &Keypair, amount: u64) {
    send_ix(svm, deposit_ix(payer, amount), &[payer]);
}

/// Withdraw from the vault (panics on failure).
pub fn withdraw_vault(svm: &mut LiteSVM, payer: &Keypair, amount: u64) {
    send_ix(svm, withdraw_ix(payer, amount), &[payer]);
}

/// Close the vault (panics on failure).
pub fn close_vault(svm: &mut LiteSVM, payer: &Keypair) {
    send_ix(svm, close_ix(payer), &[payer]);
}
