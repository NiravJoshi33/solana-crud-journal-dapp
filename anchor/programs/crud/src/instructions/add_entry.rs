use crate::constants::*;
use crate::state::JournalEntry;
use anchor_lang::prelude::*;

// define list of accounts required by the instruction
#[derive(Accounts)]
#[instruction(title: String)]
pub struct AddJournalEntry<'info> {
    // signer of the instruction
    #[account(mut)]
    // this account's data or lamports can be modified during instruction execution
    // above attribute signals Solana runtime that this account needs write access
    // enables modification: change lamport balance (deduct fees, transfer SOL etc) or modify account data (if its a data acc)
    // without `mut` attribute, the account would be readonly.
    pub payer: Signer<'info>,

    // we need a pda for this payer/author and journal entry (using title)
    #[account(
        init, // we need to initialize the account, if already initialized, throw error
        payer = payer, // account to deduct the fees
        space = ANCHOR_DISCRIMINATOR_LENGTH + JournalEntry::INIT_SPACE, // total space required for this account
        seeds = [ENTRY_SEED, payer.key().as_ref(), title.as_bytes()], // unique title per user
        bump
    )]
    pub journal_entry: Account<'info, JournalEntry>,

    // system program is required
    pub system_program: Program<'info, System>,
}
