use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Candidate {
    // The public key of the poll this candidate belongs to.
    pub poll: Pubkey,

    #[max_len(50)]
    pub name: String,

    pub total_votes: u64,
}
