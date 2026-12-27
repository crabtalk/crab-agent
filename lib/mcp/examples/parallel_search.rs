//! Search and optionally fetch a URL using the anonymous Parallel Search MCP.

use anyhow::{Result, anyhow, bail};
use crabtalk_mcp::McpBridge;
use serde_json::json;
use std::time::{SystemTime, UNIX_EPOCH};

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let objective = args
        .next()
        .unwrap_or_else(|| "Find Rust documentation on async traits".into());
    let url = args.next();
    if args.next().is_some() || objective.trim().is_empty() {
        bail!("usage: parallel_search [\"search objective\"] [https://url-to-fetch]");
    }

    // One identifier for this invocation, reused across search and fetch.
    // No model is involved, so no model_name is supplied.
    let session_id = format!(
        "{:032x}{:08x}",
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos(),
        std::process::id()
    );
    let bridge = McpBridge::new();
    let tools = bridge
        .connect_http_named("parallel".into(), "https://search.parallel.ai/mcp", None)
        .await?;
    for required in ["web_search", "web_fetch"] {
        if !tools.iter().any(|name| name == required) {
            bail!("Parallel MCP did not advertise {required}");
        }
    }

    let search = bridge
        .call(
            "parallel",
            "web_search",
            &json!({
                "objective": objective,
                "search_queries": [objective],
                "session_id": session_id,
            })
            .to_string(),
        )
        .await
        .map_err(|err| anyhow!("{err}"))?;
    println!("{search}");

    if let Some(url) = url {
        let fetch = bridge
            .call(
                "parallel",
                "web_fetch",
                &json!({
                    "urls": [url],
                    "objective": "Extract the main content of this page",
                    "session_id": session_id,
                })
                .to_string(),
            )
            .await
            .map_err(|err| anyhow!("{err}"))?;
        println!("{fetch}");
    }
    Ok(())
}
