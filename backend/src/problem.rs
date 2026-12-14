use axum::{
    Json,
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header::CONTENT_TYPE},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use uuid::Uuid;

pub const REQUEST_ID_HEADER: HeaderName = HeaderName::from_static("x-request-id");

#[derive(Debug, Serialize)]
pub struct Problem {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub title: &'static str,
    pub status: u16,
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_errors: Option<serde_json::Value>,
    pub request_id: Uuid,
}

pub fn response(status: StatusCode, request_id: Uuid) -> Response {
    let code = match status {
        StatusCode::BAD_REQUEST => "bad_request",
        StatusCode::UNAUTHORIZED => "unauthorized",
        StatusCode::FORBIDDEN => "forbidden",
        StatusCode::NOT_FOUND => "not_found",
        StatusCode::METHOD_NOT_ALLOWED => "method_not_allowed",
        StatusCode::CONFLICT => "conflict",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "unsupported_media_type",
        StatusCode::PAYLOAD_TOO_LARGE => "payload_too_large",
        StatusCode::UNPROCESSABLE_ENTITY => "validation_error",
        StatusCode::TOO_MANY_REQUESTS => "rate_limited",
        StatusCode::SERVICE_UNAVAILABLE => "service_unavailable",
        _ => "internal_error",
    };
    let title = status.canonical_reason().unwrap_or("Error");
    let problem = Problem {
        kind: "about:blank",
        title,
        status: status.as_u16(),
        code,
        detail: None,
        field_errors: None,
        request_id,
    };
    let mut result = (status, Json(problem)).into_response();
    result.headers_mut().insert(
        CONTENT_TYPE,
        HeaderValue::from_static("application/problem+json"),
    );
    result
}

pub fn normalized_error(status: StatusCode, request_id: Uuid, response: Response) -> Response {
    let headers = response.headers().clone();
    let mut normalized = self::response(status, request_id);
    for (name, value) in &headers {
        if name != CONTENT_TYPE && name.as_str() != "content-length" {
            normalized.headers_mut().insert(name.clone(), value.clone());
        }
    }
    normalized
}

pub fn insert_request_id(headers: &mut HeaderMap, id: Uuid) {
    if let Ok(value) = HeaderValue::from_str(&id.to_string()) {
        headers.insert(REQUEST_ID_HEADER, value);
    }
}

pub fn into_problem(response: Response, id: Uuid) -> Response {
    let status = response.status();
    let mut result = if status.is_client_error() || status.is_server_error() {
        normalized_error(status, id, response)
    } else {
        response
    };
    insert_request_id(result.headers_mut(), id);
    result
}
