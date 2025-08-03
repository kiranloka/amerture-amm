use anchor_lang::prelude::*;

declare_id!("8khxdRGH4aMqKKLB4WNJU51TSEgxZXBygdCXrgYVE29b");

#[program]
pub mod example_hook {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
