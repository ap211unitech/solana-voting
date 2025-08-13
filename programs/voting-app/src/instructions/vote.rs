use anchor_lang::prelude::*;

use crate::states::Candidate;

pub fn vote(ctx: Context<CreateVote>, _candidate_name: String, _poll_id: u64) -> Result<()> {
    let candidate = &mut ctx.accounts.candidate;
    candidate.total_votes += 1;
    Ok(())
}

#[derive(Accounts)]
#[instruction(candidate_name: String, poll_id: u64)]
pub struct CreateVote<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"candidate", poll_id.to_le_bytes().as_ref(), candidate_name.as_ref()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,
}
