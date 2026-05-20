use anchor_lang::prelude::*;

use crate::TurbineVault;

#[derive(Accounts)]
pub struct Close<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        close = signer,
        seeds = [b"turbine_vault", signer.key().as_ref()],
        bump
    )]
    pub turbine_vault: Account<'info, TurbineVault>,

    pub system_program: Program<'info, System>,
}
