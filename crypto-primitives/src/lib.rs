use pbkdf2::pbkdf2_hmac;
use sha2::{Sha256, Digest};
use k256::ecdsa::{SigningKey, VerifyingKey};
use k256::SecretKey;
use std::error::Error;

/// Number of PBKDF2 iterations
const A_KDF_ITERATIONS: u32 = 369;
const KEY_LENGTH: usize = 32;

/// Sacred geometric constant for salt derivation
const PISCIS_ROOT_STR: &str =
    "1732050807568877293527446341505872366942805253810380628055806";

/// Produce a deterministic 32-byte sacred salt
pub fn generate_sacred_salt(zodiac_factor: u8) -> [u8; KEY_LENGTH] {
    let data = format!("{:02}{}{}", zodiac_factor, A_KDF_ITERATIONS, PISCIS_ROOT_STR);
    let mut hasher = Sha256::new();
    hasher.update(data.as_bytes());
    hasher.finalize().into()
}

/// Perform A-KDF (PBKDF2-HMAC-SHA256)
pub fn perform_a_kdf(core_key: &[u8], zodiac_factor: u8) -> [u8; KEY_LENGTH] {
    let salt = generate_sacred_salt(zodiac_factor);
    let mut out = [0u8; KEY_LENGTH];

    pbkdf2_hmac::<Sha256>(core_key, &salt, A_KDF_ITERATIONS, &mut out);

    out
}

/// Generate ECC keypair (SecretKey + VerifyingKey) from a 32-byte private key
pub fn generate_ecc_keypair(private_key: [u8; 32]) -> Result<(SecretKey, VerifyingKey), Box<dyn Error>> {
    // Convert the byte array into the correct GenericArray type expected by k256
    let signing = SigningKey::from_bytes((&private_key).into())
        .map_err(|e| format!("Failed to create SigningKey: {}", e))?;
    let secret = SecretKey::from_bytes((&private_key).into())
        .map_err(|e| format!("Failed to create SecretKey: {}", e))?;
    let verifying = signing.verifying_key().clone();

    Ok((secret, verifying))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kdf_is_deterministic() {
        let k1 = perform_a_kdf(b"Hello", 3);
        let k2 = perform_a_kdf(b"Hello", 3);
        assert_eq!(k1, k2);
    }

    #[test]
    fn test_ecc_keypair() {
        let raw = [0x11u8; 32];
        let r = generate_ecc_keypair(raw);
        assert!(r.is_ok());
        let (_s, v) = r.unwrap();
        assert_eq!(v.to_sec1_bytes().len(), 33); // compressed format
    }
}
