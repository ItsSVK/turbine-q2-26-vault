use anchor_lang::prelude::*;

use crate::{error::VaultError, TurbineVault};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [b"turbine_vault", signer.key().as_ref()],
        bump
    )]
    pub turbine_vault: Account<'info, TurbineVault>,

    pub system_program: Program<'info, System>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        let min_rent = Rent::get()?.minimum_balance(8 + TurbineVault::INIT_SPACE);

        // Ensure the vault has enough deposited lamports above the rent reserve
        require_gte!(
            self.turbine_vault.get_lamports().saturating_sub(min_rent),
            amount,
            VaultError::InsufficientAmount
        );

        // Direct lamport transfer — the system program's Transfer CPI cannot
        // debit an account that carries data, so we manipulate lamports directly.
        // This is safe because the vault is owned by this program.
        self.turbine_vault
            .to_account_info()
            .sub_lamports(amount)?;
        self.signer.to_account_info().add_lamports(amount)?;

        Ok(())
    }
}
