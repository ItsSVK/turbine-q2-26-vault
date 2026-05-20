use anchor_lang::prelude::*;

#[derive(InitSpace)]
#[account()]
pub struct TurbineVault {
    pub bump: u8,
}
