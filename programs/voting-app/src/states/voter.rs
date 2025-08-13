use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Voter {
    pub account: Pubkey,
    pub poll_id: u64,

    #[max_len(50)]
    pub candidate_name: String,
}
