# Development status

Initial MCP stdio server and NVIDIA chat-completions adapter. The model ID must be supplied explicitly from the provider catalog. No automatic patch application or shell execution is enabled yet.

Build: cargo build --release

Set TOKENBRIDGE_ROOT to the authorized repository, TOKENBRIDGE_ALLOW_EXTERNAL=1 only after reviewing provider data policy, TOKENBRIDGE_MODEL to the exact provider model ID, and NVIDIA_API_KEY through a secure local environment. TOKENBRIDGE_MAX_CALLS defaults to 10 per process. This is a request cap, not a monetary budget.

Register the compiled binary as a local stdio MCP server in the agent configuration. The delegate_code tool returns a proposal and provider-reported usage; it does not apply changes. Secret filtering is heuristic and does not guarantee absence of sensitive data. Review every context file before authorizing transfer.

Pending: live provider validation, protocol compatibility testing, isolated patch application and test sandbox, persistent quota accounting, multi-provider routing, parallel execution, comparative benchmarks and security review.
