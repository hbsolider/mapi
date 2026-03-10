use crate::application::auth::dto::{LoginInput, LoginResult, RegisterInput, RegisterResult};
use crate::application::auth::ports::{CreateUser, UserByUsername};
use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

/// Application-level auth error (no framework types).
#[derive(Debug)]
pub enum AuthError {
    UserNotFound,
    InvalidPassword,
    UsernameTaken,
    Internal(String),
}

pub type AuthResult<T> = Result<T, AuthError>;

/// JWT claims (sub = user id, exp, iat).
#[derive(Debug, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: i32,
    pub exp: u64,
    pub iat: u64,
}

pub struct AuthService {
    jwt_secret: Vec<u8>,
    jwt_expiry_secs: u64,
}

impl AuthService {
    pub fn new(jwt_secret: &[u8], jwt_expiry_secs: u64) -> Self {
        Self {
            jwt_secret: jwt_secret.to_vec(),
            jwt_expiry_secs,
        }
    }

    fn hash_password(&self, password: &str) -> AuthResult<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        argon2
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
            .map_err(|e| AuthError::Internal(e.to_string()))
    }

    fn verify_password(&self, hash: &str, password: &str) -> AuthResult<()> {
        let parsed =
            PasswordHash::new(hash).map_err(|e| AuthError::Internal(e.to_string()))?;
        argon2::Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .map_err(|_| AuthError::InvalidPassword)
    }

    fn issue_token(&self, user_id: i32) -> AuthResult<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .as_secs();
        let claims = JwtClaims {
            sub: user_id,
            iat: now,
            exp: now + self.jwt_expiry_secs,
        };
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(&self.jwt_secret),
        )
        .map_err(|e| AuthError::Internal(e.to_string()))
    }

    pub fn register<U, C>(&self, input: RegisterInput, by_username: &U, create: &C) -> AuthResult<RegisterResult>
    where
        U: UserByUsername,
        C: CreateUser,
    {
        if by_username.find_by_username(input.username.trim())?.is_some() {
            return Err(AuthError::UsernameTaken);
        }
        let username = input.username.trim().to_string();
        if username.is_empty() {
            return Err(AuthError::Internal("username cannot be empty".into()));
        }
        let password_hash = self.hash_password(&input.password)?;
        let user = create.create(&username, &password_hash)?;
        Ok(RegisterResult {
            id: user.id,
            username: user.username,
        })
    }

    pub fn login<U>(&self, input: LoginInput, by_username: &U) -> AuthResult<LoginResult>
    where
        U: UserByUsername,
    {
        let user = by_username
            .find_by_username(input.username.trim())?
            .ok_or(AuthError::UserNotFound)?;
        self.verify_password(&user.password_hash, &input.password)?;
        let token = self.issue_token(user.id)?;
        Ok(LoginResult {
            token,
            user_id: user.id,
            username: user.username,
        })
    }
}