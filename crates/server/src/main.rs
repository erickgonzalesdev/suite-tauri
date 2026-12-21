use suite_server::{bind_addr, default_dist, serve};

#[tokio::main]
async fn main() {
    let Some(app) = suite_core::apps::requested_app() else {
        eprintln!("usage: suite --app lessorg|northline|trainer|grid-synth");
        std::process::exit(2);
    };
    let addr = bind_addr(&app);
    eprintln!("{app} on http://{addr}");
    if let Err(err) = serve(addr, default_dist(), app).await {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
