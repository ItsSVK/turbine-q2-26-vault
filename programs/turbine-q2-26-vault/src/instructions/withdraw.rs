use anchor_lang::{
    prelude::*,
    system_program::{transfer, Transfer},
};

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

        require_gte!(
            self.turbine_vault.get_lamports().saturating_sub(min_rent),
            amount,
            VaultError::InsufficientAmount
        );

        let seeds = &[
            b"turbine_vault",
            self.signer.key.as_ref(),
            &[self.turbine_vault.bump],
        ];

        let signer_seeds = &[&seeds[..]];

        let cpi_ctx = CpiContext::new_with_signer(
            self.system_program.key(),
            Transfer {
                from: self.turbine_vault.to_account_info(),
                to: self.signer.to_account_info(),
            },
            signer_seeds,
        );

        transfer(cpi_ctx, amount)?;

        Ok(())
    }
}
