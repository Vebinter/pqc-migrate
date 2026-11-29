//! pqc-migrate: Post-Quantum Cryptography migration tool
//! Генерация Kyber (key exchange) + Dilithium (signature) ключей
//! Автор: Oleg Belyaev, 29.11.2026

use pqcrypto_kyber::kyber1024;
use pqcrypto_dilithium::dilithium5;
use pqcrypto_traits::kem::{PublicKey as KEMPublicKey, SecretKey as KEMSecretKey};
use pqcrypto_traits::sign::{PublicKey as SigPublicKey, SecretKey as SigSecretKey, SignedMessage as SigSignedMessage};
use serde::{Serialize, Deserialize};

/// PQC Key Pair (Kyber1024 + Dilithium5)
#[derive(Serialize, Deserialize)]
pub struct PqcKeyPair {
    pub kyber_public: Vec<u8>,
    pub kyber_secret: Vec<u8>,
    pub dilithium_public: Vec<u8>,
    pub dilithium_secret: Vec<u8>,
    pub created_at: String,
}

/// Генерация пары PQC ключей
pub fn generate_pqc_keys() -> PqcKeyPair {
    let (kyber_pk, kyber_sk) = kyber1024::keypair();
    let (dilithium_pk, dilithium_sk) = dilithium5::keypair();
    
    PqcKeyPair {
        kyber_public: kyber_pk.as_bytes().to_vec(),
        kyber_secret: kyber_sk.as_bytes().to_vec(),
        dilithium_public: dilithium_pk.as_bytes().to_vec(),
        dilithium_secret: dilithium_sk.as_bytes().to_vec(),
        created_at: chrono::Utc::now().to_rfc3339(),
    }
}

/// Подпись сообщения Dilithium5 (возвращает signed message)
pub fn sign_message(secret_key: &[u8], message: &[u8]) -> Vec<u8> {
    let sk = dilithium5::SecretKey::from_bytes(secret_key).unwrap();
    let signed = dilithium5::sign(message, &sk);
    signed.as_bytes().to_vec()
}

/// Проверка подписи Dilithium5 (возвращает оригинальное сообщение)
pub fn verify_signature(public_key: &[u8], signed_message: &[u8]) -> Result<Vec<u8>, String> {
    let pk = dilithium5::PublicKey::from_bytes(public_key).unwrap();
    let signed = dilithium5::SignedMessage::from_bytes(signed_message).unwrap();
    match dilithium5::open(&signed, &pk) {
        Ok(msg) => Ok(msg.to_vec()),
        Err(_) => Err("Invalid signature".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_keys() {
        let keys = generate_pqc_keys();
        assert_eq!(keys.kyber_public.len(), 1568);  // Kyber1024 PK
        assert_eq!(keys.dilithium_public.len(), 2592);  // Dilithium5 PK
    }

    #[test]
    fn test_sign_verify() {
        let keys = generate_pqc_keys();
        let message = b"Hello, Post-Quantum World!";
        let signed = sign_message(&keys.dilithium_secret, message);
        let verified = verify_signature(&keys.dilithium_public, &signed).unwrap();
        assert_eq!(verified, message.to_vec());
    }
}
