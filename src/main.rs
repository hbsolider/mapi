use mapi::{api_routes, root_routes, establish_connection_and_migrate, AuthState, AuthService, UserRepository, CategoryRepository, TransactionRepository};
use std::sync::{Arc, Mutex};

#[rocket::main]
async fn main() -> Result<(), rocket::Error> {
    dotenvy::dotenv().ok();
    let conn = Arc::new(Mutex::new(establish_connection_and_migrate()));
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret-change-in-production".into());
    let jwt_expiry_secs = std::env::var("JWT_EXPIRY_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(86400); // 24 hours

    let auth_service = AuthService::new(jwt_secret.as_bytes(), jwt_expiry_secs);
    let user_repo = UserRepository(Arc::clone(&conn));
    let category_repo = CategoryRepository(Arc::clone(&conn));
    let transaction_repo = TransactionRepository(conn);

    let state = AuthState {
        auth_service,
        user_repo,
        category_repo,
        transaction_repo,
    };

    rocket::build()
        .mount("/", root_routes())
        .mount("/api", api_routes())
        .manage(state)
        .launch()
        .await
        .map(|_| ())
}
