use std::fs::File;

use tracing::info;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

use crate::node::UninitializedNode;

mod generic_error;
mod gossip;
mod message;
mod node;
mod primitives;
mod utils;

fn setup_logging(node_id: &str) -> WorkerGuard {
    let file = File::create(format!(
        "/Users/alexjesipow/coding/dist-sys/dist-sys-{}.log",
        node_id
    ))
    .expect("Could not create log file");
    let (non_blocking, guard) = tracing_appender::non_blocking(file);
    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug"));
    tracing_subscriber::registry()
        .with(env_filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(non_blocking)
                .with_ansi(false),
        )
        .try_init()
        .expect("global subscriber already set somewhere else");
    guard
}

#[tokio::main]
async fn main() {
    let mut node = UninitializedNode::initialize().await.unwrap();
    let _guard = setup_logging(node.id().as_ref());
    info!("initialized node {}", node.id());
    node.run().await.unwrap();
}
