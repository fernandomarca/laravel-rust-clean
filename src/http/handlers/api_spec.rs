use laravel::prelude::*;
use utoipa::OpenApi;

use crate::http::openapi::ApiDoc;

pub async fn show() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
