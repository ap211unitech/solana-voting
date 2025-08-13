use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Start date cannot be greater than end date")]
    InvalidDates,

    #[msg("Candidate is not in the poll")]
    CandidateNotRegistered,

    #[msg("Poll not currently active")]
    PollNotActive,

    #[msg("Poll does not exist or not found")]
    PollDoesNotExist,
}
