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

async fn get(app_state: AppState, uri: &str) -> (StatusCode, String) {
    let response = suite_server::router(app_state)
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn each_app_serves_itself_and_rejects_another_api() {
    let cases = [
        ("lessorg", "/lessorg", "/api/lessorg", "/api/songs/current"),
        ("website-builder", "/website-builder", "/api/sites", "/api/lessorg"),
        ("trainer", "/trainer", "/api/trainer/progress", "/api/sites"),
        ("grid-synth", "/grid-synth", "/api/songs/current", "/api/trainer/progress"),
    ];
    for (app, page, own_api, other_api) in cases {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.html"), format!("<html>{app}</html>")).unwrap();
        let data = tempfile::tempdir().unwrap();
        let mut app_state = state(data.path(), app);
        app_state.dist = dir.path().to_path_buf();

        let (status, body) = get(app_state.clone(), page).await;
        assert_eq!(status, StatusCode::OK, "{app} page");
        assert!(body.contains(app), "{app} page body");

        let (status, _) = get(app_state.clone(), own_api).await;
        assert_eq!(status, StatusCode::OK, "{app} own api {own_api}");

        let (status, body) = get(app_state, other_api).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{app} other api {other_api}");
        assert!(body.contains("not in this app"), "{app} rejection");
    }
}

#[tokio::test]
async fn client_routes_serve_the_app_shell() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>lessorg</html>").unwrap();
    let data = tempfile::tempdir().unwrap();
    let mut app_state = state(data.path(), "lessorg");
    app_state.dist = dir.path().to_path_buf();
    let (status, body) = get(app_state, "/lessorg").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("lessorg"));
}
