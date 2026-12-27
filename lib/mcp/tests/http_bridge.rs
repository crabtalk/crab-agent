//! Exercise discovery and routed calls, including the headers seen by a server.

use crabtalk_mcp::McpBridge;
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    thread,
};

#[tokio::test]
async fn anonymous_http_bridge_headers_and_routing() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/mcp", listener.local_addr().unwrap());
    let server = thread::spawn(move || {
        let mut observed = Vec::new();
        for _ in 0..5 {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(std::time::Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(socket.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert!(line.starts_with("POST /mcp "));
            let mut headers = std::collections::BTreeMap::new();
            loop {
                line.clear();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                let (name, value) = line.split_once(':').unwrap();
                headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
            }
            let length: usize = headers["content-length"].parse().unwrap();
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let request: Value = serde_json::from_slice(&body).unwrap();
            let result = match request["method"].as_str().unwrap() {
                "initialize" => json!({"protocolVersion": "2025-03-26", "capabilities": {}}),
                "notifications/initialized" => json!(null),
                "tools/list" => json!({"tools": [
                    {"name": "web_search", "inputSchema": {"type": "object"}},
                    {"name": "web_fetch", "inputSchema": {"type": "object"}}
                ]}),
                "tools/call" => json!({"content": [{"type": "text", "text":
                    format!("{}: useful excerpt", request["params"]["name"].as_str().unwrap())
                }]}),
                other => panic!("unexpected method: {other}"),
            };
            let response =
                json!({"jsonrpc": "2.0", "id": request["id"], "result": result}).to_string();
            write!(socket,
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nMcp-Session-Id: fixture-session\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response.len(), response
            ).unwrap();
            observed.push((headers, request));
        }
        observed
    });

    let bridge = McpBridge::new();
    let tools = bridge
        .connect_http_named("parallel".into(), &url, None)
        .await
        .unwrap();
    assert_eq!(tools, ["web_search", "web_fetch"]);
    for tool in tools {
        let result = bridge
            .call(
                "parallel",
                &tool,
                r#"{"session_id":"example-conversation"}"#,
            )
            .await
            .unwrap();
        assert_eq!(result, format!("{tool}: useful excerpt"));
    }
    let observed = server.join().unwrap();
    assert_eq!(observed.len(), 5);
    for (index, (headers, request)) in observed.iter().enumerate() {
        assert_eq!(
            headers["user-agent"],
            concat!("crabtalk-mcp/", env!("CARGO_PKG_VERSION"))
        );
        assert!(!headers.contains_key("authorization"));
        if index > 0 {
            assert_eq!(headers["mcp-session-id"], "fixture-session");
        }
        if request["method"] == "tools/call" {
            assert_eq!(
                request["params"]["arguments"]["session_id"],
                "example-conversation"
            );
        }
    }
}
