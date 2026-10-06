# crabtalk-mcp

An MCP (Model Context Protocol) client and bridge: a JSON-RPC 2.0 client over
stdio, HTTP or SSE, a fleet of connected peers with a tool cache, and
config-driven load with port-file discovery.

## Features

Pick exactly one HTTP backend and one TLS backend; the wrong combination is a
`compile_error!` rather than a link failure.

| | Options |
|---|---|
| HTTP | `hyper` (default), `reqwest` |
| TLS  | `native-tls` (default), `rustls` |

`hyper` is the more compact one — it skips reqwest's cookie store, redirect
logic, and decoders that MCP never uses.

## Parallel Search example

Run [the example](examples/parallel_search.rs) from the workspace root:

```bash
cargo run -p crabtalk-mcp --example parallel_search -- \
  "Rust async trait documentation" https://doc.rust-lang.org/book/
```

It connects to `https://search.parallel.ai/mcp` through `McpBridge`, discovers
the tools, calls `web_search`, and prints the returned text. The optional second
argument calls `web_fetch` for that URL and prints its excerpts. Omit both
arguments to run the default search. No LLM or Parallel API key is needed;
the example passes no authorization and does not read saved credentials.
Search and fetch share one session identifier per invocation.

The default HTTP backend is `hyper`. To run the same example with `reqwest`:

```bash
cargo run -p crabtalk-mcp --no-default-features --features reqwest,native-tls \
  --example parallel_search -- "Rust async trait documentation"
```

Both HTTP backends send `User-Agent: crabtalk-mcp/<crate version>` on MCP
requests. The example is opt-in and changes no agent configuration.
Parallel's anonymous endpoint is free for light use, with lower rate limits
than authenticated access. See the [Search MCP documentation](https://docs.parallel.ai/integrations/mcp/search-mcp)
for current schemas and limits. Network, rate-limit, and tool errors are returned
to the caller; each HTTP call retains the client's 30-second timeout.

## License

Apache-2.0
