use axum::body::Body;
use axum::http::{Request, StatusCode};
use suite_core::license::Status;
use suite_core::workshop::Workshop;
use suite_server::{router, AppState};
use std::sync::Arc;
use tower::ServiceExt;

fn state(dir: &std::path::Path) -> AppState {
    AppState {
        license: Status {
            enforced: false,
            allowed: true,
            mode: "development".into(),
            detail: "bypass".into(),
        },
        workshop: Arc::new(Workshop::open(dir.to_path_buf(), None).unwrap()),
        dist: std::path::PathBuf::from("dist"),
    }
}

#[tokio::test]
async fn outline_and_song_are_seeded() {
    let dir = tempfile::tempdir().unwrap();
    let seed = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../storage/org");
    let workshop = Workshop::open(dir.path().to_path_buf(), Some(&seed)).unwrap();
    let app = router(AppState {
        license: Status {
            enforced: false,
            allowed: true,
            mode: "development".into(),
            detail: "bypass".into(),
        },
        workshop: Arc::new(workshop),
        dist: std::path::PathBuf::from("dist"),
    });

    let outline = app
        .clone()
        .oneshot(Request::builder().uri("/api/lessorg").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(outline.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(outline.into_body(), 1024 * 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("outline"));

    let song = app
        .oneshot(Request::builder().uri("/api/songs/current").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(song.status(), StatusCode::OK);
}

#[tokio::test]
async fn client_routes_serve_the_app_shell() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>suite</html>").unwrap();
    let data = tempfile::tempdir().unwrap();
    let mut app_state = state(data.path());
    app_state.dist = dir.path().to_path_buf();
    let page = suite_server::router(app_state)
        .oneshot(Request::builder().uri("/lessorg").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("suite"));
}
