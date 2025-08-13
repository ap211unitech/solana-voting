#![allow(deprecated)]

use anchor_lang::prelude::*;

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
        let poll = &mut ctx.accounts.poll;

        poll.id = poll_id;
        poll.title = poll_title;
        poll.description = poll_description;
        poll.start_date = poll_start_date;
        poll.end_date = poll_end_date;
        poll.total_candidates = 0;

        Ok(())
    }

    pub fn create_candidate(
        ctx: Context<CreateCandidate>,
        candidate_name: String,
        _poll_id: u64,
    ) -> Result<()> {
        let (poll, candidate) = (&mut ctx.accounts.poll, &mut ctx.accounts.candidate);

        poll.total_candidates += 1;

        candidate.poll = poll.key();
        candidate.name = candidate_name;
        candidate.total_votes = 0;

        Ok(())
    }

    pub fn vote(ctx: Context<CreateVote>, _candidate_name: String, _poll_id: u64) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate;
        candidate.total_votes += 1;
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct CreatePoll<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + Poll::INIT_SPACE,
        seeds = [b"poll", poll_id.to_le_bytes().as_ref()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub id: u64,

    #[max_len(50)]
    pub title: String,

    #[max_len(200)]
    pub description: String,
    pub start_date: u64,
    pub end_date: u64,
    pub total_candidates: u64,
}

#[derive(Accounts)]
#[instruction(candidate_name: String, poll_id: u64)]
pub struct CreateCandidate<'info> {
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

#[account]
#[derive(InitSpace)]
pub struct Candidate {
    // The public key of the poll this candidate belongs to.
    pub poll: Pubkey,

    #[max_len(50)]
    pub name: String,

    pub total_votes: u64,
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

    pub system_program: Program<'info, System>,
}
