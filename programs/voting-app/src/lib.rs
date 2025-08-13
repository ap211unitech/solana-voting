#![allow(deprecated)]

mod errors;
mod instructions;
mod states;

use anchor_lang::prelude::*;

use instructions::*;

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

    pub fn vote(ctx: Context<CreateVote>, candidate_name: String, poll_id: u64) -> Result<()> {
        instructions::vote(ctx, candidate_name, poll_id)
    }
}
