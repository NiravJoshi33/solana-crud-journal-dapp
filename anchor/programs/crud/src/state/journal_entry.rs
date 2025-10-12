use anchor_lang::prelude::*;

// we need to define the shape of the journal entry struct
// https://www.anchor-lang.com/docs/basics/program-structure#account-attribute
#[account]
#[derive(InitSpace)] // precalculate space required
pub struct JournalEntry {
    #[max_len(32)]
    pub title: String,

    #[max_len(1024)]
    pub content: String,

    pub author: Pubkey,

    pub created_at: i64,
    pub updated_at: i64,
}

const _: () = {
    use crate::constants::*;

    // since its not safe to use constants for defining max length,
    // we use literals and perform compile time check to make sure
    // constants match with the set values (prevent drift)
    assert!(32 == MAX_TITLE_LENGTH);
    assert!(1024 == MAX_CONTENT_LENGTH);
};
