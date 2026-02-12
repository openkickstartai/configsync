use sha2::{Sha256, Digest};
use base64::{Engine as _, engine::general_purpose};
use crate::{Result, ConfigSyncError};

pub struct CryptoManager {
    key: Vec<u8>,
}

impl CryptoManager {
    pub fn new(password: &str) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        let key = hasher.finalize().to_vec();
        
        Self { key }
    }

    pub fn encrypt(&self, data: &[u8]) -> Result<String> {
        // Simple XOR encryption for demonstration
        let encrypted: Vec<u8> = data
            .iter()
            .enumerate()
            .map(|(i, &byte)| byte ^ self.key[i % self.key.len()])
            .collect();
        
        Ok(general_purpose::STANDARD.encode(&encrypted))
    }

    pub fn decrypt(&self, encrypted_data: &str) -> Result<Vec<u8>> {
        let encrypted_bytes = general_purpose::STANDARD
            .decode(encrypted_data)
            .map_err(|e| ConfigSyncError::Validation(format!("Base64 decode error: {}", e)))?;
        
        let decrypted: Vec<u8> = encrypted_bytes
            .iter()
            .enumerate()
            .map(|(i, &byte)| byte ^ self.key[i % self.key.len()])
            .collect();
        
        Ok(decrypted)
    }

    pub fn hash_file(&self, data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }

    pub fn verify_integrity(&self, data: &[u8], expected_hash: &str) -> bool {
        let actual_hash = self.hash_file(data);
        actual_hash == expected_hash
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypt_decrypt() {
        let crypto = CryptoManager::new("test_password");
        let original = b"Hello, World!";
        
        let encrypted = crypto.encrypt(original).unwrap();
        let decrypted = crypto.decrypt(&encrypted).unwrap();
        
        assert_eq!(original, decrypted.as_slice());
    }

    #[test]
    fn test_hash_verification() {
        let crypto = CryptoManager::new("test_password");
        let data = b"test data";
        
        let hash = crypto.hash_file(data);
        assert!(crypto.verify_integrity(data, &hash));
        assert!(!crypto.verify_integrity(b"different data", &hash));
    }
}