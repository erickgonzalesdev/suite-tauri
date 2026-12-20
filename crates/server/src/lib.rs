use axum::extract::{Path, State};
use axum::http::{header, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use suite_core::license::{self, Status as LicenseStatus};
use suite_core::notes::{Draft, Store};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::path::Path as FsPath;
use tower_http::cors::{Any, CorsLayer};

#[derive(Clone)]
pub struct AppState {
    pub license: LicenseStatus,
    pub store: Arc<Store>,
    pub dist: PathBuf,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/up", get(health))
        .route("/api/license", get(license_status))
        .route("/api/notes", get(list_notes).post(create_note))
        .route(
            "/api/notes/:id",
            get(show_note).put(update_note).delete(delete_note),
        )
        .fallback(spa)
        .layer(
            CorsLayer::new()
                .allow_origin([
                    "http://tauri.localhost".parse().unwrap(),
                    "https://tauri.localhost".parse().unwrap(),
                    "tauri://localhost".parse().unwrap(),
                    "http://127.0.0.1:5174".parse().unwrap(),
                    "http://localhost:5174".parse().unwrap(),
                ])
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .with_state(Arc::new(state))
}

async fn spa(State(state): State<Arc<AppState>>, uri: Uri) -> Response {
    let requested = uri.path().trim_start_matches('/');
    if safe_asset(requested) {
        let file = state.dist.join(requested);
        if file.is_file() {
            return file_response(&file);
        }
    }
    file_response(&state.dist.join("index.html"))
}

fn safe_asset(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

fn file_response(path: &FsPath) -> Response {
    match std::fs::read(path) {
        Ok(bytes) => (
            StatusCode::OK,
            [(header::CONTENT_TYPE, content_type(path))],
            bytes,
        )
            .into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

fn content_type(path: &FsPath) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("ico") => "image/x-icon",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

pub async fn serve(addr: SocketAddr, dist: PathBuf) -> std::io::Result<()> {
    let license = license::check().await;
    let store = Store::open(Store::data_dir()).map_err(std::io::Error::other)?;
    let state = AppState {
        license,
        store: Arc::new(store),
        dist,
    };
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, router(state)).await
}

pub fn default_dist() -> PathBuf {
    if let Ok(path) = std::env::var("SUITE_DIST") {
        return PathBuf::from(path);
    }
    let candidates = [PathBuf::from("dist"), PathBuf::from("../dist")];
    candidates
        .into_iter()
        .find(|path| path.join("index.html").is_file())
        .unwrap_or_else(|| PathBuf::from("dist"))
}

pub fn bind_addr() -> SocketAddr {
    let port = std::env::var("SUITE_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8091);
    SocketAddr::from(([127, 0, 0, 1], port))
}

async fn health(State(state): State<Arc<AppState>>) -> Response {
    if state.license.allowed {
        (StatusCode::OK, "ok").into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, state.license.detail.clone()).into_response()
    }
}

async fn license_status(State(state): State<Arc<AppState>>) -> Json<LicenseStatus> {
    Json(state.license.clone())
}

async fn list_notes(State(state): State<Arc<AppState>>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.store.list() {
        Ok(notes) => Json(notes).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn create_note(State(state): State<Arc<AppState>>, Json(draft): Json<Draft>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.store.create(&draft) {
        Ok(note) => (StatusCode::CREATED, Json(note)).into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn show_note(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.store.get(&id) {
        Ok(Some(note)) => Json(note).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn update_note(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(draft): Json<Draft>,
) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.store.update(&id, &draft) {
        Ok(Some(note)) => Json(note).into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

async fn delete_note(State(state): State<Arc<AppState>>, Path(id): Path<String>) -> Response {
    if let Some(blocked) = blocked(&state) {
        return blocked;
    }
    match state.store.delete(&id) {
        Ok(true) => StatusCode::NO_CONTENT.into_response(),
        Ok(false) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => (StatusCode::INTERNAL_SERVER_ERROR, err.to_string()).into_response(),
    }
}

fn blocked(state: &AppState) -> Option<Response> {
    if state.license.allowed {
        None
    } else {
        Some(
            (
                StatusCode::FORBIDDEN,
                Json(serde_json::json!({ "error": state.license.detail })),
            )
                .into_response(),
        )
    }
}
