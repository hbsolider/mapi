use serde::Serialize;

/// Success response shape: { message, data, code }
#[derive(Debug, Serialize)]
pub struct ApiSuccess<T> {
    pub message: &'static str,
    pub data: T,
    pub code: u16,
}

impl<T: Serialize> ApiSuccess<T> {
    pub fn ok(data: T) -> Self {
        Self {
            message: "Success",
            data,
            code: 200,
        }
    }

    pub fn created(data: T) -> Self {
        Self {
            message: "Created",
            data,
            code: 201,
        }
    }
}

/// Error response shape: { message, error?, code }. `error` only in dev.
#[derive(Debug, Serialize)]
pub struct ApiError {
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub code: u16,
}

fn is_dev() -> bool {
    std::env::var("DEBUG").as_deref() == Ok("true")
        || std::env::var("RUST_ENV").as_deref() == Ok("development")
}

impl ApiError {
    pub fn new(message: impl Into<String>, code: u16, detail: Option<String>) -> Self {
        Self {
            message: message.into(),
            error: if is_dev() { detail } else { None },
            code,
        }
    }

    pub fn bad_request(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::new(message, 400, detail)
    }

    pub fn unauthorized(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::new(message, 401, detail)
    }

    pub fn not_found(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::new(message, 404, detail)
    }

    pub fn conflict(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::new(message, 409, detail)
    }

    pub fn internal(message: impl Into<String>, detail: Option<String>) -> Self {
        Self::new(message, 500, detail)
    }
}