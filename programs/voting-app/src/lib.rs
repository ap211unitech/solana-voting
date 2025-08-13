#![allow(deprecated)]

mod errors;
mod instructions;
mod states;

use anchor_lang::prelude::*;

use instructions::*;
use states::*;

declare_id!("7svjAuxeHQrGvBjZa2uZuocKSXogXTdNHa3UYRpkLXKm");

#[program]
pub mod voting_app {
    use super::*;

    pub fn create_poll(
        ctx: Context<CreatePoll>,
        poll_id: u64,
        poll_title: String,
        poll_description: String,
        poll_start_date: u64,
        poll_end_date: u64,
    ) -> Result<()> {
        instructions::create_poll(
            ctx,
            poll_id,
            poll_title,
            poll_description,
            poll_start_date,
            poll_end_date,
        )
    }

    pub fn register_candidate(
        ctx: Context<RegisterCandidate>,
        candidate_name: String,
        poll_id: u64,
    ) -> Result<()> {
        instructions::register_candidate(ctx, candidate_name, poll_id)
    }

    pub fn vote(ctx: Context<CreateVote>, _candidate_name: String, _poll_id: u64) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate;
        candidate.total_votes += 1;
        Ok(())
    }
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
