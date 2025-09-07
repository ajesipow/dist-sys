use tracing::info;

use crate::logging::setup_logging;
use crate::node::UninitializedNode;

mod generic_error;
mod gossip;
mod logging;
mod message;
mod node;
mod primitives;
mod utils;

#[tokio::main]
async fn main() {
    let mut node = UninitializedNode::initialize().await.unwrap();
    let _guard = setup_logging(node.id().as_ref());
    info!("initialized node {}", node.id());
    node.run().await.unwrap();
}
