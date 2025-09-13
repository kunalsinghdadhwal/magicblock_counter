use anchor_lang::prelude::*;

declare_id!("AXzLyZr5KJ2am5DXjeSqgZxipN9LVzcBBDhzvKZqfo8B");

#[program]
pub mod counter {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
