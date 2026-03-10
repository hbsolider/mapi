use super::AuthResult;
use crate::domain::User;

/// Port: find user by username. Implemented by infrastructure (e.g. UserRepository).
pub trait UserByUsername {
    fn find_by_username(&self, username: &str) -> AuthResult<Option<User>>;
}

/// Port: persist a new user. Implemented by infrastructure.
pub trait CreateUser {
    fn create(&self, username: &str, password_hash: &str) -> AuthResult<User>;
}