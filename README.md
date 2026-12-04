<p align="center"><img src="assets/banner.svg" alt="TokenBridge — Think smarter. Code cheaper." width="100%"></p>

<p align="center"><a href="README.tr.md">Türkçe</a> · <b>English</b> · <a href="https://keygen.ltd">Keygen LTD</a></p>

<p align="center"><img alt="Rust" src="https://img.shields.io/badge/Rust-2024-orange?logo=rust"> <img alt="MCP stdio" src="https://img.shields.io/badge/MCP-stdio-0d9488"> <img alt="GPL v3" src="https://img.shields.io/badge/License-GPLv3-blue"></p>

# TokenBridge

**Keep the reasoning. Delegate the implementation.** TokenBridge is a local Rust MCP server that lets a coding agent delegate bounded Rust implementation tasks to external AI models, while retaining review and architectural control.

![Architecture](assets/architecture.svg)

## What it does

- Sends selected source files and a task to an explicitly authorized model.
- Returns a unified Git patch, provider-reported token usage and request latency.
- Delegates up to four independent tasks in parallel and reports overlapping patch paths.
- Applies reviewed Rust patches to detached Git worktrees, without modifying the primary working tree.
- Runs offline Cargo tests in a restricted Docker container.
- Enforces per-process and persistent daily request limits.

TokenBridge is not a Codex replacement, transparent API proxy or zero-token solution. The agent still uses its own tokens for planning, tool calls and review. Model usage and pricing depend on the provider.

## Model providers

| Provider | Configuration | Status |
| --- | --- | --- |
| NVIDIA API (Nemotron and compatible chat models) | NVIDIA_API_KEY, TOKENBRIDGE_MODEL | Adapter implemented; live request not verified |
| OpenAI Chat Completions | OPENAI_API_KEY, TOKENBRIDGE_OPENAI_MODEL, TOKENBRIDGE_ALLOW_PAID=1 | Optional; live request not verified |

Select the exact model ID listed by the provider. Nemotron 3 Ultra availability and access must be confirmed in the NVIDIA catalog. No automatic paid fallback, local model inference or arbitrary API endpoint support is included.

## Coding agent compatibility

| Client | Connection | Verification |
| --- | --- | --- |
| OpenAI Codex | Local MCP stdio | Intended primary client; live client test pending |
| Claude Code | Local MCP stdio | Protocol-compatible candidate; not tested |
| GitHub Copilot in VS Code | Local MCP stdio | Protocol-compatible candidate; not tested |
| Other MCP clients | Local stdio | Depends on client support; not tested |

TokenBridge implements MCP tool listing and calls over stdio. It is a standalone executable, not an installed marketplace extension. The MCP protocol integration tests are separate from full client compatibility.

## Installation

Requirements: current stable Rust (at least 1.89), Cargo and Git. Linux is the tested CI platform. Windows and macOS are not validated; use a Linux environment for the Docker test runner. The repository currently requires authorized access.

```bash
git clone https://github.com/KeygenLTD/TokenBridge.git
cd TokenBridge
cargo build --release
cargo test --all-targets
```

The executable is `target/release/tokenbridge` (with `.exe` on Windows). The server communicates via stdin/stdout rather than a web interface.

## Connect to Codex

Add a local server to your Codex configuration, normally `~/.codex/config.toml`. Replace the example absolute paths and model ID with your actual values. Create the private state directory first and supply NVIDIA_API_KEY securely in the environment that launches Codex.

```toml
[mcp_servers.tokenbridge]
command = "/absolute/path/TokenBridge/target/release/tokenbridge"
env_vars = ["NVIDIA_API_KEY"]

[mcp_servers.tokenbridge.env]
TOKENBRIDGE_ROOT = "/absolute/path/your-rust-project"
TOKENBRIDGE_MODEL = "YOUR_PUBLISHED_NVIDIA_MODEL_ID"
TOKENBRIDGE_ALLOW_EXTERNAL = "1"
TOKENBRIDGE_QUOTA_FILE = "/absolute/private/state/quota.log"
TOKENBRIDGE_DAILY_CALLS = "20"
TOKENBRIDGE_MAX_CALLS = "10"
```

Restart the client and check that the four tools are listed. Other MCP clients can register the same executable and environment using their local stdio configuration. Client references: [Codex](https://developers.openai.com/learn/docs-mcp), [Claude Code](https://code.claude.com/docs/en/overview), [VS Code](https://code.visualstudio.com/docs/agents/reference/mcp-configuration).

## MCP tools

| Tool | Arguments / behavior |
| --- | --- |
| delegate_code | task, files, authorize_external_transfer; optional provider (defaults to nvidia). Returns a proposed patch and usage. |
| delegate_batch | tasks (1–4), authorize_external_transfer. Each task supplies task, files and optional provider. Returns results and overlap flag. |
| stage_patch | patch, approved. Creates a detached Git worktree from HEAD. |
| test_worktree | workspace, approved. Runs Cargo tests offline with a configured container image. |

Example agent instruction:

> Delegate the implementation of the requested Rust function to TokenBridge using delegate_code and only the necessary source files. Review the proposed diff before staging it. Test the staged worktree if sandbox execution is configured. Do not merge without review.

## Optional patch and test configuration

Set TOKENBRIDGE_ALLOW_PATCH=1 and TOKENBRIDGE_WORKTREES to an existing private directory outside the target repository. Enable only for trusted repositories.

For test execution, install Docker and GNU timeout on Linux, configure TOKENBRIDGE_ALLOW_TEST=1 and TOKENBRIDGE_TEST_IMAGE with the digest of a trusted preloaded Rust image containing the target's dependency cache. The target must have Cargo.lock. Source files are mounted read-only, networking is disabled and resource limits are applied. See [configuration and security details](docs/development.md).

## Security and limits

External model output is untrusted. Explicitly authorize the selected files before transfer; secret detection is heuristic, not a guarantee. Never commit API keys. Patches are limited to regular Rust files under src/. The server does not automatically merge changes. Docker isolation is not a security guarantee; use a dedicated trusted environment. Request quotas do not constitute a monetary budget.

## Verification

[![Rust checks](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml)

See [GitHub Actions](https://github.com/KeygenLTD/TokenBridge/actions) for actual compilation and integration-test results. Live model requests, individual MCP clients and comparative token savings are not yet verified. No production-readiness claim is made.

## License

[GNU GPL v3.0](LICENSE) · [Keygen LTD](https://keygen.ltd)
