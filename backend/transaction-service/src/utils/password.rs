use crate::error::AppError;
use bcrypt::{hash, verify, DEFAULT_COST};

/// Hashes a password using bcrypt
pub fn hash_password(password: &str) -> Result<String, AppError> {
    let hashed = hash(password, DEFAULT_COST).map_err(|e| AppError::Internal(e.to_string()))?;
    Ok(hashed)
}

/// Validates if the provided password matches the hashed password
pub fn verify_password(password: &str, hashed_password: &str) -> bool {
    verify(password, hashed_password).unwrap_or(false)
}
