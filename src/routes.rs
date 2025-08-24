use axum::{
    extract::{Path, State},
    http::{Request, StatusCode},
    response::IntoResponse,
    routing::{get, post},
    Router, Json,
    body::Body, // ✅ important: axum's reexported Body, not hyper::Body
    handler::Handler, // ✅ for `.into_service()`
};

use sqlx::PgPool;
use uuid::Uuid;
use tracing::{error, info};
use std::io::{Error as IoError, ErrorKind};

use futures_util::TryStreamExt;
use multer::{Multipart as MulterMultipart, parse_boundary};
use http_body_util::BodyExt; // 👈 gives us `.into_data_stream()`

use crate::{db, models::*};



pub fn routes(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(|| async { "🫖 ok" }))
        .route("/teas", post(create_tea))
        .route("/teas/:genre", get(get_teas_by_genre))
        .route("/upload-photo/:id/:kind", post(upload_photo))
        .route("/photo/:id/:type", get(get_photo))
       // .layer(TraceLayer::new_for_http())
        .with_state(pool)
}

async fn create_tea(
    State(pool): State<PgPool>,
    Json(payload): Json<NewTea>,
) -> Result<Json<Uuid>, (axum::http::StatusCode, String)> {
    db::insert_tea(&pool, payload)
        .await
        .map(Json)
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

async fn get_teas_by_genre(
    State(pool): State<PgPool>,
    Path(genre): Path<String>,
) -> Result<Json<Vec<Tea>>, (axum::http::StatusCode, String)> {
    let parsed_genre = genre
        .parse::<TeaGenre>()
        .map_err(|_| (axum::http::StatusCode::BAD_REQUEST, format!("Invalid genre: {}", genre)))?;

    db::get_teas_by_genre(&pool, parsed_genre)
        .await
        .map(Json)
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

pub async fn upload_photo(
    Path((id, kind)): Path<(Uuid, String)>,
    State(pool): State<PgPool>,
    body: Body,
) -> Result<StatusCode, (StatusCode, String)> {
    info!("🧪 Entered upload_photo");

    let stream = TryStreamExt::map_err(body.into_data_stream(), |err| {
        IoError::new(ErrorKind::Other, format!("Body stream error: {err}"))
    });

    // TEMPORARY: replace with real boundary parsing
    let boundary = "--boundary";
    let mut multipart = MulterMultipart::new(stream, boundary.to_string());

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| (StatusCode::BAD_REQUEST, format!("Multipart error: {e}")))? 
    {
        let name = field.name().unwrap_or("unnamed");
        let filename = field.file_name().unwrap_or("nofilename");

        info!("📦 Field: {}", name);
        info!("📁 Filename: {}", filename);

        let data = field
            .bytes()
            .await
            .map_err(|e| (StatusCode::BAD_REQUEST, format!("Read error: {e}")))?;

        info!("✅ Read {} bytes", data.len());

        let result = match kind.as_str() {
            "dry" => db::update_photo(&pool, id, Some(data.to_vec()), None).await,
            "wet" => db::update_photo(&pool, id, None, Some(data.to_vec())).await,
            _ => return Err((StatusCode::BAD_REQUEST, "Invalid kind".into())),
        };

        result.map_err(|e| {
            error!("❌ DB update failed: {e}");
            (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
        })?;
    }

    Ok(StatusCode::OK)
}

async fn get_photo(
    Path((id, kind)): Path<(Uuid, String)>,
    State(pool): State<PgPool>,
) -> Result<impl IntoResponse, (axum::http::StatusCode, String)> {
    let tea = db::get_tea_by_id(&pool, id)
        .await
        .map_err(|e| (axum::http::StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let bytes = match kind.as_str() {
        "dry" => tea.dry_photo,
        "wet" => tea.wet_photo,
        _ => return Err((axum::http::StatusCode::BAD_REQUEST, "Invalid type".to_string())),
    };

    let photo = bytes.ok_or((axum::http::StatusCode::NOT_FOUND, "No photo found".to_string()))?;

    Ok((
        [("Content-Type", "image/jpeg")],
        photo,
    ))
}


