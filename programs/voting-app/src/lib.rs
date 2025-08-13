use anchor_lang::prelude::*;

declare_id!("5H4f782e8FstMdfrihrkmno2QcZrV1seffjELq1cvXea");

#[program]
pub mod voting_app {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
