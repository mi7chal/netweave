use axum::{
    body::Body,
    http::{header, HeaderValue, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "web/dist"]
pub struct WebAssets;

/// Serves static files embedded into the binary, with SPA client-side routing fallback to `index.html`.
pub async fn spa_handler(uri: Uri) -> Response {
    let raw_path = uri.path().trim_start_matches('/');
    let path = if raw_path.is_empty() {
        "index.html"
    } else {
        raw_path
    };

    // 1. Try exact file match
    if let Some(file) = WebAssets::get(path) {
        let mime = mime_guess::from_path(path).first_or_octet_stream();
        let cache_control = if path.starts_with("assets/") {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };

        return (
            StatusCode::OK,
            [
                (
                    header::CONTENT_TYPE,
                    if path.ends_with(".html") {
                        HeaderValue::from_static("text/html; charset=utf-8")
                    } else {
                        HeaderValue::from_str(mime.as_ref()).unwrap_or_else(|_| {
                            HeaderValue::from_static("application/octet-stream")
                        })
                    },
                ),
                (
                    header::CACHE_CONTROL,
                    HeaderValue::from_static(cache_control),
                ),
            ],
            Body::from(file.data),
        )
            .into_response();
    }

    // 2. SPA fallback: for any route not matching a physical file (e.g. /devices, /networks),
    // serve index.html to allow client-side Svelte routing.
    if let Some(index) = WebAssets::get("index.html") {
        return (
            StatusCode::OK,
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            ],
            Body::from(index.data),
        )
            .into_response();
    }

    (StatusCode::NOT_FOUND, "Web assets not found").into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_spa_serves_index_html_on_root() {
        let response = spa_handler(Uri::from_static("/")).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn test_spa_serves_index_html_on_client_route() {
        let response = spa_handler(Uri::from_static("/devices/123")).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/html; charset=utf-8"
        );
    }

    #[tokio::test]
    async fn test_spa_serves_static_asset() {
        let response = spa_handler(Uri::from_static("/favicon.svg")).await;
        assert_eq!(response.status(), StatusCode::OK);
        let content_type = response
            .headers()
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap();
        assert!(content_type.contains("svg"));
    }
}
