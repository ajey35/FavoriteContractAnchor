use anchor_lang::prelude::*;

declare_id!("2B8RRgYDK4EwEsn8GNGokfrwcn316At9HsmACgEKVFkk");

#[program]
pub mod fav_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
