#![allow(clippy::result_large_err)]

use anchor_lang::prelude::*;

declare_id!("FqzkXZdwYjurnUKetJCAvaUw5WAqbwzU6gZEwydeEfqS");

#[program]
pub mod aperture_program{
    use super::*;
    use anchor_lang::solana_program::{instruction::Instruction, program::{invoke,invoke_signed}, pubkey};


    pub fn proxy_swap(    ctx:Context<ProxySwap>,
    amount_in:u64,
    minimum_amount_out:u64,
)->Result<()>{
        let allowed_hook_program=pubkey!("Hook11111111111111111111111111");
        require_keys_eq!(
        ctx.accounts.transfer_hook_program.key(),
        allowed_hook_program,
        ApertureError:HookNotWhiteListed
    );

        let mut ix_data=vec![];
        ix_data.extend_from_slice(&);
    }

}
