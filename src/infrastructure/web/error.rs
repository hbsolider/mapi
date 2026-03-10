use crate::application::category::CategoryError;
use crate::application::{AuthError, TransactionError};
use crate::infrastructure::web::response::ApiError;
use rocket::http::Status;
use rocket::response::Responder;
use rocket::serde::json::Json;
use rocket::{response, Request};

#[derive(Debug)]
pub struct ApiErrorResponse {
    pub inner: ApiError,
    pub status: Status,
}

impl ApiErrorResponse {
    pub fn from_auth(e: AuthError) -> Self {
        let (message, code, detail): (String, u16, Option<String>) = match &e {
            AuthError::UserNotFound => ("User not found".to_string(), 401, Some(format!("{:?}", e))),
            AuthError::InvalidPassword => ("Invalid password".to_string(), 401, Some(format!("{:?}", e))),
            AuthError::UsernameTaken => ("Username already taken".to_string(), 409, Some(format!("{:?}", e))),
            AuthError::Internal(s) => ("Internal error".to_string(), 500, Some(s.clone())),
        };
        let status = match code {
            401 => Status::Unauthorized,
            409 => Status::Conflict,
            500 => Status::InternalServerError,
            _ => Status::BadRequest,
        };
        Self {
            inner: ApiError::new(message, code, Some(detail.unwrap_or_default())),
            status,
        }
    }

    pub fn from_category(e: CategoryError) -> Self {
        let (message, code, detail): (String, u16, Option<String>) = match &e {
            CategoryError::NotFound => ("Category not found".to_string(), 404, Some(format!("{:?}", e))),
            CategoryError::NameTaken => ("Category name already taken".to_string(), 409, Some(format!("{:?}", e))),
            CategoryError::Internal(s) => ("Internal error".to_string(), 500, Some(s.clone())),
        };
        let status = match code {
            404 => Status::NotFound,
            409 => Status::Conflict,
            500 => Status::InternalServerError,
            _ => Status::BadRequest,
        };
        Self {
            inner: ApiError::new(message, code, detail),
            status,
        }
    }

    pub fn from_transaction(e: TransactionError) -> Self {
        let (message, code, detail): (String, u16, Option<String>) = match &e {
            TransactionError::NotFound => ("Transaction not found".to_string(), 404, Some(format!("{:?}", e))),
            TransactionError::InvalidReference => ("Invalid user_id or category_id".to_string(), 400, Some(format!("{:?}", e))),
            TransactionError::Internal(s) => ("Internal error".to_string(), 500, Some(s.clone())),
        };
        let status = match code {
            400 => Status::BadRequest,
            404 => Status::NotFound,
            500 => Status::InternalServerError,
            _ => Status::BadRequest,
        };
        Self {
            inner: ApiError::new(message, code, detail),
            status,
        }
    }
}

impl<'r> Responder<'r, 'static> for ApiErrorResponse {
    fn respond_to(self, req: &'r Request<'_>) -> response::Result<'static> {
        Json(self.inner).respond_to(req).map(|mut r| {
            r.set_status(self.status);
            r
        })
    }
}