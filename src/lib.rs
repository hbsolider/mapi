mod schema;
mod domain;
mod application;
mod infrastructure;

pub use schema::*;
pub use domain::{User, Category, Transaction};
pub use application::{
    AuthError, AuthResult, AuthService, LoginInput, LoginResult, RegisterInput, RegisterResult,
    CategoryError, CategoryResult, CategoryRepo, CategoryService,
    CreateCategoryInput, UpdateCategoryInput, CategoryResponse,
    TransactionError, TransactionResult, TransactionRepo, TransactionService,
    CreateTransactionInput, UpdateTransactionInput, TransactionResponse,
};
pub use infrastructure::db::{UserRepository, CategoryRepository, TransactionRepository};
pub use infrastructure::web::routes::{api_routes, root_routes, AuthState};
pub use infrastructure::web::{ApiError, ApiErrorResponse, ApiSuccess};

use diesel::sqlite::SqliteConnection;
use diesel::Connection;
use diesel_migrations::{embed_migrations, MigrationHarness};

pub const MIGRATIONS: diesel_migrations::EmbeddedMigrations = embed_migrations!();

/// Establish SQLite connection and run pending migrations.
pub fn establish_connection_and_migrate() -> SqliteConnection {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "mapi.db".into());
    let mut conn = SqliteConnection::establish(&database_url)
        .unwrap_or_else(|e| panic!("Error connecting to {}: {}", database_url, e));
    conn.run_pending_migrations(MIGRATIONS)
        .unwrap_or_else(|e| panic!("Error running migrations: {}", e));
    conn
}
