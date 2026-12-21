use std::net::{SocketAddr, TcpStream};
use std::time::Duration;
use suite_server::{bind_addr, default_dist, serve};
use tauri::{WebviewUrl, WebviewWindowBuilder};

pub fn run() {
    adopt_repo_root();
    let Some(app_id) = suite_core::apps::requested_app() else {
        eprintln!("usage: suite-desktop --app lessorg|northline|trainer|grid-synth");
        std::process::exit(2);
    };
    let spec = suite_core::apps::find(&app_id).expect("app");
    let addr = bind_addr(&app_id);
    let served = app_id.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        runtime.block_on(async move {
            if let Err(err) = serve(addr, default_dist(), served).await {
                eprintln!("{err}");
            }
        });
    });
    wait_for(addr);

    let title = spec.name.to_string();
    let url = window_url(addr, spec.path);
    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", url.clone())
                .title(&title)
                .inner_size(960.0, 720.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

fn window_url(addr: SocketAddr, path: &str) -> WebviewUrl {
    let dev = SocketAddr::from(([127, 0, 0, 1], 5174));
    if cfg!(debug_assertions) && TcpStream::connect_timeout(&dev, Duration::from_millis(150)).is_ok() {
        WebviewUrl::External(format!("http://127.0.0.1:5174{path}").parse().unwrap())
    } else {
        // Debug builds rewrite the bundled app URL to the Vite dev server.
        // When that server is not running, load the interface this process serves.
        WebviewUrl::External(format!("http://{addr}{path}").parse().unwrap())
    }
}

fn adopt_repo_root() {
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.file_name().and_then(|name| name.to_str()) == Some("src-tauri") {
            if let Some(parent) = cwd.parent() {
                let _ = std::env::set_current_dir(parent);
            }
        }
    }
}

fn wait_for(addr: SocketAddr) {
    for _ in 0..50 {
        if TcpStream::connect_timeout(&addr, Duration::from_millis(100)).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
