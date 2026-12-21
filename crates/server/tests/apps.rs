use axum::body::Body;
use axum::http::{Request, StatusCode};
use suite_core::license::Status;
use suite_core::workshop::Workshop;
use suite_server::AppState;
use std::sync::Arc;
use tower::ServiceExt;

fn state(dir: &std::path::Path, app: &str) -> AppState {
    AppState {
        license: Status {
            enforced: false,
            allowed: true,
            mode: "development".into(),
            detail: "bypass".into(),
        },
        workshop: Arc::new(Workshop::open(dir.to_path_buf(), None).unwrap()),
        dist: std::path::PathBuf::from("dist"),
        app: app.into(),
    }
}

#[tokio::test]
async fn one_app_serves_itself_and_rejects_another_api() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>grid-synth</html>").unwrap();
    let data = tempfile::tempdir().unwrap();
    let mut app_state = state(data.path(), "grid-synth");
    app_state.dist = dir.path().to_path_buf();

    let page = suite_server::router(app_state.clone())
        .oneshot(Request::builder().uri("/grid-synth").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("grid-synth"));

    let song = suite_server::router(app_state.clone())
        .oneshot(Request::builder().uri("/api/songs/current").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(song.status(), StatusCode::OK);

    let other = suite_server::router(app_state)
        .oneshot(Request::builder().uri("/api/lessorg").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(other.status(), StatusCode::NOT_FOUND);
    let bytes = axum::body::to_bytes(other.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("not in this app"));
}

#[tokio::test]
async fn client_routes_serve_the_app_shell() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>suite</html>").unwrap();
    let data = tempfile::tempdir().unwrap();
    let mut app_state = state(data.path(), "lessorg");
    app_state.dist = dir.path().to_path_buf();
    let page = suite_server::router(app_state)
        .oneshot(Request::builder().uri("/lessorg").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("suite"));
}
