use suite_server::{bind_addr, default_dist, serve};

#[tokio::main]
async fn main() {
    let addr = bind_addr();
    eprintln!("suite on http://{addr}");
    if let Err(err) = serve(addr, default_dist()).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
