use crate::constants::*;
use crate::errors::JournalError;
use anchor_lang::prelude::*;

pub fn validate_title(title: &str) -> Result<()> {
    require!(!title.is_empty(), JournalError::EmptyTitle);
    require!(title.len() <= MAX_TITLE_LENGTH, JournalError::TitleTooLong);
    require!(title.len() >= MIN_TITLE_LENGTH, JournalError::TitleTooShort);

    require!(
        title
            .chars()
            .all(|c| c.is_alphanumeric() || c.is_whitespace() || c == '_' || c == '-'),
        JournalError::InvalidTitleCharacters
    );

    Ok(())
}

pub fn validate_content(content: &str) -> Result<()> {
    require!(!content.is_empty(), JournalError::EmptyContent);
    require!(
        content.len() <= MAX_CONTENT_LENGTH,
        JournalError::ContentTooLong
    );
    require!(
        content.len() >= MIN_CONTENT_LENGTH,
        JournalError::ContentTooShort
    );
    Ok(())
}
