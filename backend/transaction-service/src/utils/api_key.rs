use crate::models::auth::ApiKeyGeneration;
use uuid::Uuid;

fn get_secret() -> Vec<u8> {
    std::env::var("API_KEY_SECRET")
        .unwrap_or_else(|_| "change-this-secret-min-32-chars".to_string())
        .into_bytes()
}

/// Generate a self-verifying API key with all necessary components
/// Format: sk_live_<account_id>_<hmac_signature>
/// Returns: ApiKeyGeneration struct with api_key, key_hash, and key_prefix
pub fn generate_api_key(account_id: Uuid) -> ApiKeyGeneration {
    use base64::{engine::general_purpose, Engine as _};
    use hmac::{Hmac, Mac};
    use sha2::{Sha256};

    type HmacSha256 = Hmac<Sha256>;

    let mut mac = HmacSha256::new_from_slice(&get_secret()).expect("HMAC secret key must be valid");

    mac.update(account_id.as_bytes());
    let signature = mac.finalize().into_bytes();

    let sig_b64 = general_purpose::URL_SAFE_NO_PAD.encode(&signature);

    let api_key = format!("sk_live_{}_{}", account_id, sig_b64);

    let key_hash = generate_key_hash(api_key.clone());

    let key_prefix = sig_b64.chars().take(8).collect();

    ApiKeyGeneration {
        api_key,
        key_hash,
        key_prefix,
    }
}
/// Verify API key and extract account_id
/// Returns Some(account_id) if valid, None if invalid
pub fn get_account_id(api_key: &str) -> Option<Uuid> {
    use base64::{engine::general_purpose, Engine as _};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    type HmacSha256 = Hmac<Sha256>;

    let mut parts = api_key.splitn(4, '_');

    let sk = parts.next()?;
    let live = parts.next()?;
    let account_id_str = parts.next()?;
    let provided_sig_b64 = parts.next()?;

    if sk != "sk" || live != "live" {
        return None;
    }

    let account_id = Uuid::parse_str(account_id_str).ok()?;

    let provided_sig = general_purpose::URL_SAFE_NO_PAD
        .decode(provided_sig_b64)
        .ok()?;

    let mut mac = HmacSha256::new_from_slice(&get_secret()).expect("HMAC secret key must be valid");

    mac.update(account_id.as_bytes());

    mac.verify_slice(&provided_sig).ok()?;

    Some(account_id)
}

pub fn generate_key_hash(key: String) -> String {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    let key_hash = format!("{:x}", hasher.finalize());
    key_hash
}
