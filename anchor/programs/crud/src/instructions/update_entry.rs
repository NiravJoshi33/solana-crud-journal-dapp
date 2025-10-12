use crate::constants::*;
use crate::errors::JournalError;
use crate::state::JournalEntry;
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(title: String)]
pub struct UpdateJournalEntry<'info> {
    #[account(mut)] // we are going to change its lamport balance by deducting tx fees
    pub author: Signer<'info>,

    #[account(
        mut, // we are going to make changes in data
        seeds = [ENTRY_SEED, author.key().as_ref(), title.as_bytes()],
        bump,
        has_one = author @ JournalError::Unauthorized,
    )]
    pub journal_entry: Account<'info, JournalEntry>,
}
