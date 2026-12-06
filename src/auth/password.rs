use crate::error::AppError;
use argon2::PasswordHasher;

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let argon2 = argon2::Argon2::default();
    let hash = argon2.hash_password(password.as_bytes())?;

    Ok(hash.to_string())
}
