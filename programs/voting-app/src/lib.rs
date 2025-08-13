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
