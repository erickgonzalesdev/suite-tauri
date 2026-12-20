use axum::body::Body;
use axum::http::{Request, StatusCode};
use suite_core::license::Status;
use suite_core::notes::Store;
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
        store: Arc::new(Store::open(dir).unwrap()),
        dist: std::path::PathBuf::from("dist"),
    }
}

#[tokio::test]
async fn create_read_and_delete_a_note() {
    let dir = tempfile::tempdir().unwrap();
    let app = router(state(dir.path()));

    let created = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/notes")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"title":"Desk","body":"A local note."}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(created.status(), StatusCode::CREATED);
    let bytes = axum::body::to_bytes(created.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let note: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let id = note["id"].as_str().unwrap().to_string();

    let shown = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/notes/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(shown.status(), StatusCode::OK);

    let listed = app
        .clone()
        .oneshot(Request::builder().uri("/api/notes").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(listed.status(), StatusCode::OK);
    let list_bytes = axum::body::to_bytes(listed.into_body(), 1024 * 1024)
        .await
        .unwrap();
    assert!(String::from_utf8_lossy(&list_bytes).contains("Desk"));

    let deleted = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/notes/{id}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(deleted.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn client_routes_serve_the_app_shell() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("index.html"), "<html>suite</html>").unwrap();
    let mut app_state = state(dir.path());
    app_state.dist = dir.path().to_path_buf();
    let page = suite_server::router(app_state)
        .oneshot(Request::builder().uri("/notes").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(page.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(page.into_body(), 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("suite"));
}
