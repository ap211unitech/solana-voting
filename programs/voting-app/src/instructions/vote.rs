use anchor_lang::prelude::*;

use crate::{
    errors::ErrorCode,
    states::{Candidate, Poll, Voter},
};

pub fn vote(ctx: Context<CreateVote>, _candidate_name: String, _poll_id: u64) -> Result<()> {
    let (signer, voter, candidate, poll) = (
        &mut ctx.accounts.signer,
        &mut ctx.accounts.voter,
        &mut ctx.accounts.candidate,
        &mut ctx.accounts.poll,
    );

    if candidate.poll != poll.key() {
        return Err(ErrorCode::CandidateNotRegistered.into());
    }

    let current_timestamp = Clock::get()?.unix_timestamp as u64;

    if current_timestamp < poll.start_date || current_timestamp > poll.end_date {
        return Err(ErrorCode::PollNotActive.into());
    }

    voter.poll_id = poll.id;
    voter.candidate_name = candidate.name.clone();
    voter.account = signer.key().clone();

    candidate.total_votes += 1;

    Ok(())
}

#[derive(Accounts)]
#[instruction(candidate_name: String, poll_id: u64)]
pub struct CreateVote<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Voter::INIT_SPACE,
        seeds = [b"voter", poll_id.to_le_bytes().as_ref(), signer.key.as_ref()],
        bump
    )]
    pub voter: Account<'info, Voter>,

    #[account(
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    #[account(
        mut,
        seeds = [b"candidate", poll_id.to_le_bytes().as_ref(), candidate_name.as_ref()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,

    pub system_program: Program<'info, System>,
}
