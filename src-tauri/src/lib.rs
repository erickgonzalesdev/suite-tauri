use std::net::{SocketAddr, TcpStream};
use std::time::Duration;
use suite_server::{bind_addr, default_dist, serve};
use tauri::{WebviewUrl, WebviewWindowBuilder};

pub fn run() {
    adopt_repo_root();
    let addr = bind_addr();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("runtime");
        runtime.block_on(async move {
            if let Err(err) = serve(addr, default_dist()).await {
                eprintln!("{err}");
            }
        });
    });
    wait_for(addr);

    tauri::Builder::default()
        .setup(move |app| {
            let url = format!("http://{addr}");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url.parse().unwrap()))
                .title("suite")
                .inner_size(960.0, 720.0)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running suite");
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
