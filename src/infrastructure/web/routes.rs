use crate::application::category::{CategoryService, CreateCategoryInput, UpdateCategoryInput};
use crate::application::transaction::{TransactionService, CreateTransactionInput, UpdateTransactionInput};
use crate::application::{LoginInput, RegisterInput, AuthService};
use crate::infrastructure::db::{CategoryRepository, TransactionRepository, UserRepository};
use crate::infrastructure::web::error::ApiErrorResponse;
use crate::infrastructure::web::response::ApiSuccess;
use rocket::http::ContentType;
use rocket::response::content::RawHtml;
use rocket::serde::json::Json;
use rocket::State;

pub struct AuthState {
    pub auth_service: AuthService,
    pub user_repo: UserRepository,
    pub category_repo: CategoryRepository,
    pub transaction_repo: TransactionRepository,
}

/// Root health check for load balancers and platforms (e.g. Render).
#[rocket::get("/")]
pub fn health() -> &'static str {
    "OK"
}

#[rocket::get("/openapi.yaml")]
pub fn openapi_spec() -> (ContentType, &'static str) {
    (
        ContentType::new("application", "yaml"),
        include_str!("../../../openapi.yaml"),
    )
}

#[rocket::get("/doc")]
pub fn openapi_doc() -> RawHtml<&'static str> {
    RawHtml(
        r#"<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <title>Mapi API Docs</title>
    <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist/swagger-ui.css" />
  </head>
  <body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist/swagger-ui-bundle.js"></script>
    <script>
      window.onload = () => {
        window.ui = SwaggerUIBundle({
          url: '/api/openapi.yaml',
          dom_id: '#swagger-ui'
        });
      };
    </script>
  </body>
</html>
"#,
    )
}

#[rocket::post("/register", data = "<input>")]
pub fn register(
    state: &State<AuthState>,
    input: Json<RegisterInput>,
) -> Result<Json<ApiSuccess<crate::application::RegisterResult>>, ApiErrorResponse> {
    state
        .auth_service
        .register(
            input.into_inner(),
            &state.user_repo,
            &state.user_repo,
        )
        .map(|data| Json(ApiSuccess::created(data)))
        .map_err(ApiErrorResponse::from_auth)
}

#[rocket::post("/login", data = "<input>")]
pub fn login(
    state: &State<AuthState>,
    input: Json<LoginInput>,
) -> Result<Json<ApiSuccess<crate::application::LoginResult>>, ApiErrorResponse> {
    state
        .auth_service
        .login(input.into_inner(), &state.user_repo)
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_auth)
}

// Category CRUD
#[rocket::get("/categories")]
pub fn list_categories(
    state: &State<AuthState>,
) -> Result<Json<ApiSuccess<Vec<crate::application::CategoryResponse>>>, ApiErrorResponse> {
    CategoryService::list(&state.category_repo)
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_category)
}

#[rocket::get("/categories/<id>")]
pub fn get_category(
    state: &State<AuthState>,
    id: i32,
) -> Result<Json<ApiSuccess<crate::application::CategoryResponse>>, ApiErrorResponse> {
    CategoryService::get_by_id(&state.category_repo, id)
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_category)
}

#[rocket::post("/categories", data = "<input>")]
pub fn create_category(
    state: &State<AuthState>,
    input: Json<CreateCategoryInput>,
) -> Result<Json<ApiSuccess<crate::application::CategoryResponse>>, ApiErrorResponse> {
    CategoryService::create(&state.category_repo, input.into_inner())
        .map(|data| Json(ApiSuccess::created(data)))
        .map_err(ApiErrorResponse::from_category)
}

#[rocket::put("/categories/<id>", data = "<input>")]
pub fn update_category(
    state: &State<AuthState>,
    id: i32,
    input: Json<UpdateCategoryInput>,
) -> Result<Json<ApiSuccess<crate::application::CategoryResponse>>, ApiErrorResponse> {
    CategoryService::update(&state.category_repo, id, input.into_inner())
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_category)
}

#[rocket::delete("/categories/<id>")]
pub fn delete_category(
    state: &State<AuthState>,
    id: i32,
) -> Result<Json<ApiSuccess<()>>, ApiErrorResponse> {
    CategoryService::delete(&state.category_repo, id)
        .map(|_| Json(ApiSuccess::ok(())))
        .map_err(ApiErrorResponse::from_category)
}

// Transaction CRUD
#[rocket::get("/transactions")]
pub fn list_transactions(
    state: &State<AuthState>,
) -> Result<Json<ApiSuccess<Vec<crate::application::TransactionResponse>>>, ApiErrorResponse> {
    TransactionService::list(&state.transaction_repo)
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_transaction)
}

#[rocket::get("/transactions/<id>")]
pub fn get_transaction(
    state: &State<AuthState>,
    id: i32,
) -> Result<Json<ApiSuccess<crate::application::TransactionResponse>>, ApiErrorResponse> {
    TransactionService::get_by_id(&state.transaction_repo, id)
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_transaction)
}

#[rocket::post("/transactions", data = "<input>")]
pub fn create_transaction(
    state: &State<AuthState>,
    input: Json<CreateTransactionInput>,
) -> Result<Json<ApiSuccess<crate::application::TransactionResponse>>, ApiErrorResponse> {
    TransactionService::create(&state.transaction_repo, input.into_inner())
        .map(|data| Json(ApiSuccess::created(data)))
        .map_err(ApiErrorResponse::from_transaction)
}

#[rocket::put("/transactions/<id>", data = "<input>")]
pub fn update_transaction(
    state: &State<AuthState>,
    id: i32,
    input: Json<UpdateTransactionInput>,
) -> Result<Json<ApiSuccess<crate::application::TransactionResponse>>, ApiErrorResponse> {
    TransactionService::update(&state.transaction_repo, id, input.into_inner())
        .map(|data| Json(ApiSuccess::ok(data)))
        .map_err(ApiErrorResponse::from_transaction)
}

#[rocket::delete("/transactions/<id>")]
pub fn delete_transaction(
    state: &State<AuthState>,
    id: i32,
) -> Result<Json<ApiSuccess<()>>, ApiErrorResponse> {
    TransactionService::delete(&state.transaction_repo, id)
        .map(|_| Json(ApiSuccess::ok(())))
        .map_err(ApiErrorResponse::from_transaction)
}

pub fn api_routes() -> Vec<rocket::Route> {
    rocket::routes![
        register,
        login,
        list_categories,
        get_category,
        create_category,
        update_category,
        delete_category,
        list_transactions,
        get_transaction,
        create_transaction,
        update_transaction,
        delete_transaction,
        openapi_spec,
        openapi_doc,
    ]
}

/// Routes mounted at `/` (health check for deployment).
pub fn root_routes() -> Vec<rocket::Route> {
    rocket::routes![health]
}