/// Authentication and authorization module
///
/// Handles JWT tokens and API key validation.

use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,  // Subject (user/agent ID)
    pub exp: u64,     // Expiration time
    pub iat: u64,     // Issued at
    pub role: String, // Role (admin, agent, viewer)
}

pub struct AuthManager {
    secret: String,
}

impl AuthManager {
    pub fn new(secret: String) -> Self {
        Self { secret }
    }

    /// Generate a JWT token for an agent or user
    pub fn generate_token(
        &self,
        subject: String,
        role: String,
        expires_in_secs: u64,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Time went backwards")
            .as_secs();

        let claims = Claims {
            sub: subject,
            exp: now + expires_in_secs,
            iat: now,
            role,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
    }

    /// Validate a JWT token
    pub fn validate_token(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let validation = Validation::default();
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &validation,
        )?;

        Ok(token_data.claims)
    }

    /// Check if a token has a specific role
    pub fn has_role(&self, token: &str, required_role: &str) -> bool {
        match self.validate_token(token) {
            Ok(claims) => claims.role == required_role || claims.role == "admin",
            Err(_) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_validate_token() {
        let auth = AuthManager::new("test_secret".to_string());

        let token = auth
            .generate_token("agent-123".to_string(), "agent".to_string(), 3600)
            .unwrap();

        let claims = auth.validate_token(&token).unwrap();
        assert_eq!(claims.sub, "agent-123");
        assert_eq!(claims.role, "agent");
    }

    #[test]
    fn test_has_role() {
        let auth = AuthManager::new("test_secret".to_string());

        let token = auth
            .generate_token("user-1".to_string(), "admin".to_string(), 3600)
            .unwrap();

        assert!(auth.has_role(&token, "admin"));
        assert!(auth.has_role(&token, "viewer")); // admin has all roles
    }
}
