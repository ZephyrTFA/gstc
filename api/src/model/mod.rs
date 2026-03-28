pub mod dock;
pub mod port;

use actix_web::{Responder, body::BoxBody, http::StatusCode};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ApiResponse<T> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inner: Option<String>,
    #[serde(skip)]
    pub status_code: StatusCode,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            data: Some(data),
            error: None,
            inner: None,
            status_code: StatusCode::OK,
        }
    }

    pub fn error(error: impl AsRef<str>, status_code: StatusCode) -> Self {
        Self {
            data: None,
            error: Some(error.as_ref().to_string()),
            inner: None,
            status_code,
        }
    }

    pub fn error_inner(
        error: impl AsRef<str>,
        inner: impl ToString,
        status_code: StatusCode,
    ) -> Self {
        Self {
            data: None,
            error: Some(error.as_ref().to_string()),
            inner: Some(inner.to_string()),
            status_code,
        }
    }
}

impl<T: Serialize> Responder for ApiResponse<T> {
    type Body = BoxBody;
    fn respond_to(self, _: &actix_web::HttpRequest) -> actix_web::HttpResponse<Self::Body> {
        let status_code = self.status_code;
        let body = serde_json::to_string(&self).unwrap();
        actix_web::HttpResponse::build(status_code)
            .content_type("application/json")
            .body(body)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Pagination<T> {
    pub data: Vec<T>,
    pub total: i64,
    pub page: u32,
    pub per_page: u32,
}

impl<T: Serialize> Pagination<T> {
    pub fn new(data: Vec<T>, total: i64, page: u32, per_page: u32) -> Self {
        Self {
            data,
            total,
            page,
            per_page,
        }
    }
}

impl<T: Serialize> Responder for Pagination<T> {
    type Body = BoxBody;
    fn respond_to(self, _: &actix_web::HttpRequest) -> actix_web::HttpResponse<Self::Body> {
        let status_code = StatusCode::OK;
        let body = serde_json::to_string(&self).unwrap();
        actix_web::HttpResponse::build(status_code)
            .content_type("application/json")
            .body(body)
    }
}

pub struct PaginationConfig {
    pub page: u32,
    pub per_page: u32,
}

impl Default for PaginationConfig {
    fn default() -> Self {
        Self {
            page: 1,
            per_page: 10,
        }
    }
}
