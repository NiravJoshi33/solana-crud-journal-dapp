use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::JournalError;
use crate::state::JournalEntry;

#[derive(Accounts)]
#[instruction(title: String)]
pub struct DeleteJournalEntry<'info> {
    #[account(mut)] // this instruction will make changes in lamport balance of acc
    pub author: Signer<'info>,

    #[account(
        mut,
        seeds = [ENTRY_SEED, author.key().as_ref(), title.as_bytes()],
        bump,
        has_one = author @ JournalError::Unauthorized,
        close = author,
    )]
    pub journal_entry: Account<'info, JournalEntry>,
}
