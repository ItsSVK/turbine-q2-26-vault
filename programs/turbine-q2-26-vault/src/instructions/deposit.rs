use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

use crate::{error::VaultError, TurbineVault};

#[derive(Accounts)]
pub struct Deposit<'info> {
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

impl<'info> Deposit<'info> {
    pub fn deposit(&mut self, amount: u64) -> Result<()> {
        require_gt!(
            amount,
            Rent::get()?.minimum_balance(0),
            VaultError::InvalidAmount
        );

        let cpi_ctx = CpiContext::new(
            self.system_program.key(),
            Transfer {
                from: self.signer.to_account_info(),
                to: self.turbine_vault.to_account_info(),
            },
        );

        transfer(cpi_ctx, amount)?;

        Ok(())
    }
}
