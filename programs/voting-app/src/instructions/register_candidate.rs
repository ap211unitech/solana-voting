use anchor_lang::prelude::*;

use crate::{
    errors::ErrorCode,
    states::{Candidate, Poll},
};

pub fn register_candidate(
    ctx: Context<RegisterCandidate>,
    candidate_name: String,
    poll_id: u64,
) -> Result<()> {
    let (poll, candidate) = (&mut ctx.accounts.poll, &mut ctx.accounts.candidate);

    if poll.id != poll_id {
        return Err(ErrorCode::PollDoesNotExist.into());
    }

    poll.total_candidates += 1;

    candidate.poll = poll.key();
    candidate.name = candidate_name;
    candidate.total_votes = 0;

    Ok(())
}

#[derive(Accounts)]
#[instruction(candidate_name: String, poll_id: u64)]
pub struct RegisterCandidate<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    #[account(
        init,
        payer = signer,
        space = 8 + Candidate::INIT_SPACE,
        seeds = [b"candidate", poll_id.to_le_bytes().as_ref(), candidate_name.as_ref()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,

    pub system_program: Program<'info, System>,
}
