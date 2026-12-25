//! A server that strips an uploaded image (SPEC-083).
//!
//! `POST /strip` takes the image as the request body and answers with the same
//! image with its personal metadata removed (`StripPolicy::AllPii`): `200` and
//! the bytes, `422` and the library's reason when it refuses the file, `413`
//! above 32 MiB. It is a starting point: no authentication, no rate limit, no
//! timeout.
//!
//! ```text
//! cargo run --release --example axum_upload -- 127.0.0.1:3000
//! curl --data-binary @photo.jpg http://127.0.0.1:3000/strip -o stripped.jpg
//! ```
//!
//! The first line on standard output is `listening on http://ADDR`; with the
//! address `127.0.0.1:0` the system picks a free port and that line says which.
//! axum and tokio are dev-dependencies of this crate; `exif-core` has none.

use axum::body::Bytes;
use axum::extract::DefaultBodyLimit;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::Router;
use exif_core::{sanitize, StripPolicy};

/// The largest upload accepted, in bytes. Over it the answer is `413`.
const MAX_BODY: usize = 32 * 1024 * 1024;

async fn strip(body: Bytes) -> Response {
    match sanitize(&body, StripPolicy::AllPii) {
        Ok(clean) => ([(header::CONTENT_TYPE, "application/octet-stream")], clean).into_response(),
        Err(refusal) => (StatusCode::UNPROCESSABLE_ENTITY, refusal.to_string()).into_response(),
    }
}

fn app() -> Router {
    Router::new()
        .route("/strip", post(strip))
        .layer(DefaultBodyLimit::max(MAX_BODY))
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:3000".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, app()).await
}
