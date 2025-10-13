use anchor_lang::prelude::*;

declare_id!("EtbD4LJ5whMFZ1XnR6mZjW6ku6qNPRsGDQcz3ouTitKH");
pub use crate::ID as CRUD_PROGRAM_ID;

mod constants;
mod errors;
mod instructions;
pub mod state;
mod validations;

use instructions::*;
use validations::*;

#[program]
pub mod crud {
    use super::*;

    // we need 3 functions
    // add journal entry
    pub fn add_journal_entry(
        ctx: Context<AddJournalEntry>,
        title: String,
        content: String,
    ) -> Result<()> {
        // input validation
        validate_title(&title)?;
        validate_content(&content)?;

        let journal_entry = &mut ctx.accounts.journal_entry;
        journal_entry.title = title;
        journal_entry.content = content;
        journal_entry.author = ctx.accounts.payer.key();
        journal_entry.created_at = Clock::get()?.unix_timestamp;
        journal_entry.updated_at = Clock::get()?.unix_timestamp;

        Ok(())
    }

    // update journal entry
    pub fn update_journal_entry(
        ctx: Context<UpdateJournalEntry>,
        _title: String, // we are using title for deriving PDA in instruction but not in fn logic
        new_content: String,
    ) -> Result<()> {
        validate_content(&new_content)?;
        let existing_entry = &mut ctx.accounts.journal_entry;

        existing_entry.content = new_content;
        existing_entry.updated_at = Clock::get()?.unix_timestamp;

        Ok(())
    }

    // delete journal entry
    pub fn delete_journal_entry(ctx: Context<DeleteJournalEntry>, _title: String) -> Result<()> {
        // account closing is handled by account attributes of `DeleteJournalEntry`
        Ok(())
    }
}
