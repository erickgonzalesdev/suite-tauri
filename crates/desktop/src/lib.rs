use std::net::{SocketAddr, TcpStream};
use std::time::Duration;
use suite_server::{bind_addr, default_dist, serve};
use tauri::{WebviewUrl, WebviewWindowBuilder};

pub fn run(app_id: &str, dev_port: u16, context: tauri::Context) {
    adopt_project_root();
    let spec = suite_core::apps::find(app_id).expect("app");
    let addr = bind_addr(app_id);
    let served = app_id.to_string();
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
    let url = window_url(addr, spec.path, dev_port);
    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", url.clone())
                .title(&title)
                .inner_size(960.0, 720.0)
                .build()?;
            Ok(())
        })
        .run(context)
        .expect("error while running the app");
}

fn window_url(addr: SocketAddr, path: &str, dev_port: u16) -> WebviewUrl {
    let dev = SocketAddr::from(([127, 0, 0, 1], dev_port));
    if cfg!(debug_assertions) && TcpStream::connect_timeout(&dev, Duration::from_millis(150)).is_ok() {
        WebviewUrl::External(format!("http://127.0.0.1:{dev_port}{path}").parse().unwrap())
    } else {
        WebviewUrl::External(format!("http://{addr}{path}").parse().unwrap())
    }
}

fn adopt_project_root() {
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
