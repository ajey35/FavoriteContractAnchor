use anchor_lang::prelude::*;

declare_id!("5g2a732RHtQjL8nMpwLgX3BWSHZnRRNGnddutuUeSETd");

pub const ANCHOR_DESCRIMINATOR_SIZE: usize = 8;

#[program]
pub mod favorite_program {
    use super::*;
    pub fn initialize_fav_account(
        ctx: Context<InitFav>,
        number: u32,
        color: String,
        hobbies: Vec<String>,
    ) -> Result<()> {
        let _user_pubkey = ctx.accounts.user.key();
        msg!("Greeting from the Program {}", ctx.program_id);
        msg!(
            "User with Key {} Has Fav Number {} and Fav color {} ",
            _user_pubkey,
            number,
            color
        );
        msg!("Hobbies {:?}", hobbies);
        ctx.accounts.fav.set_inner(FavStore {
            number,
            color,
            hobbies,
        });
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct FavStore {
    pub number: u32,
    #[max_len(50)]
    pub color: String,
    #[max_len(5, 50)]
    pub hobbies: Vec<String>,
}

#[derive(Accounts)]
pub struct InitFav<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init_if_needed,
        payer=user,
        seeds=[b"fav",user.key().as_ref()],
        space=ANCHOR_DESCRIMINATOR_SIZE+FavStore::INIT_SPACE,
        bump
    )]
    pub fav: Account<'info, FavStore>,
    pub system_program: Program<'info, System>,
}

