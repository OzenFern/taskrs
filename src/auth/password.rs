use crate::error::AppError;
use argon2::password_hash::phc;
use argon2::{PasswordHasher, PasswordVerifier};

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let argon2 = argon2::Argon2::default();
    let hash = argon2.hash_password(password.as_bytes())?;

    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let argon2 = argon2::Argon2::default();
    let parsed_hash = phc::PasswordHash::new(hash)?;

    let parsed_hash = argon2
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok();

    Ok(parsed_hash)
}
