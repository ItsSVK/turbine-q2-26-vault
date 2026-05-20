use anchor_lang::prelude::*;

use crate::TurbineVault;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer = signer,
        seeds = [b"turbine_vault", signer.key().as_ref()],
        space = 8 + TurbineVault::INIT_SPACE,
        bump
    )]
    pub turbine_vault: Account<'info, TurbineVault>,
    pub system_program: Program<'info, System>,
}

impl<'info> Initialize<'info> {
    pub fn initialize(&mut self, bumps: &InitializeBumps) -> Result<()> {
        self.turbine_vault.set_inner(TurbineVault {
            bump: bumps.turbine_vault,
        });
        Ok(())
    }
}
