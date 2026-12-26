use axum::Router;
use clap::Parser;
use tower_http::services::ServeDir;

#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = ".".into())]
    dir: String,

    #[arg(short, long, default_value_t = 3000)]
    port: i32,
}

fn log_message(args: &Args) {
    let dir = if args.dir == "." {
        "current directory"
    } else {
        &args.dir
    };

    println!("[INFO] serving {} on port {}", dir, args.port);
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let app = Router::new().fallback_service(ServeDir::new(&args.dir));

    let address = format!("0.0.0.0:{}", args.port);
    log_message(&args);

    let listener = tokio::net::TcpListener::bind(&address).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
