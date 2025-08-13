use anchor_lang::prelude::*;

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
