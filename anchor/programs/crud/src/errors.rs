use anchor_lang::prelude::*;

#[error_code]
pub enum JournalError {
    #[msg("Title cannot be empty")]
    EmptyTitle,

    #[msg("Title is too long (max 32 characters)")]
    TitleTooLong,

    #[msg("Title is too short (min 1 character)")]
    TitleTooShort,

    #[msg("Invalid title characters")]
    InvalidTitleCharacters,

    #[msg("Content cannot be empty")]
    EmptyContent,

    #[msg("Content is too long (max 1024 characters)")]
    ContentTooLong,

    #[msg("Content is too short (min 1 character)")]
    ContentTooShort,

    #[msg("Account not authorized")]
    Unauthorized,
}
