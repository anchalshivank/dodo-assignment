use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::sync::OnceLock;
use tracing::info;
use uuid::Uuid;

static ENCODING_KEY: OnceLock<EncodingKey> = OnceLock::new();
static DECODING_KEY: OnceLock<DecodingKey> = OnceLock::new();

const PRIVATE_KEY_PATH: &str = "keys/jwt_private.pem";
const PUBLIC_KEY_PATH: &str = "keys/jwt_public.pem";

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub iss: String,
}

/// Initialize JWT keys - loads from files or generates new ones
pub fn init_jwt_keys() -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all("keys")?;

    if !Path::new(PRIVATE_KEY_PATH).exists() || !Path::new(PUBLIC_KEY_PATH).exists() {
        info!("JWT keys not found, generating new RSA key pair...");
        generate_rsa_keys()?;
        info!("JWT keys generated at keys/jwt_private.pem and keys/jwt_public.pem");
    }

    let private_pem = fs::read_to_string(PRIVATE_KEY_PATH)?;
    let public_pem = fs::read_to_string(PUBLIC_KEY_PATH)?;

    let encoding_key = EncodingKey::from_rsa_pem(private_pem.as_bytes())?;
    let decoding_key = DecodingKey::from_rsa_pem(public_pem.as_bytes())?;

    ENCODING_KEY
        .set(encoding_key)
        .map_err(|_| "Encoding key already initialized")?;

    DECODING_KEY
        .set(decoding_key)
        .map_err(|_| "Decoding key already initialized")?;

    info!("JWT keys loaded successfully");
    Ok(())
}

/// Generate RSA key pair using OpenSSL
fn generate_rsa_keys() -> Result<(), Box<dyn std::error::Error>> {
    use std::process::Command;

    let output = Command::new("openssl")
        .args(["genrsa", "-out", PRIVATE_KEY_PATH, "2048"])
        .output()?;

    if !output.status.success() {
        return Err("Failed to generate private key".into());
    }

    let output = Command::new("openssl")
        .args([
            "rsa",
            "-in",
            PRIVATE_KEY_PATH,
            "-pubout",
            "-out",
            PUBLIC_KEY_PATH,
        ])
        .output()?;

    if !output.status.success() {
        return Err("Failed to generate public key".into());
    }

    Ok(())
}

pub fn create_token(account_id: Uuid) -> Result<String, jsonwebtoken::errors::Error> {
    let encoding_key = ENCODING_KEY.get().expect("JWT keys not initialized");

    let now = Utc::now();
    let expiry = now + Duration::hours(24);

    let claims = Claims {
        sub: account_id.to_string(),
        exp: expiry.timestamp(),
        iat: now.timestamp(),
        iss: "transaction-service".to_string(),
    };

    encode(&Header::new(Algorithm::RS256), &claims, encoding_key)
}

pub fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
    let decoding_key = DECODING_KEY.get().expect("JWT keys not initialized");

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_issuer(&["transaction-service"]);

    let token_data = decode::<Claims>(token, decoding_key, &validation)?;
    Ok(token_data.claims)
}
