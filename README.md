<p align="center"><img src="assets/banner.svg" alt="TokenBridge — Think smarter. Code cheaper." width="100%"></p>

<p align="center"><b>Keep the reasoning. Delegate the implementation.</b></p>
<p align="center">
  <img alt="Language: Rust" src="https://img.shields.io/badge/Language-Rust-orange?style=flat-square&amp;logo=rust">
  <img alt="Protocol: MCP" src="https://img.shields.io/badge/Protocol-MCP-0d9488?style=flat-square">
  <img alt="License: GPL-3.0" src="https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square">
  <img alt="Status: Development" src="https://img.shields.io/badge/Status-Development-yellow?style=flat-square">
</p>

<p align="center"><b>English</b> · <a href="README.tr.md">Türkçe</a> · <a href="https://keygen.ltd">Keygen LTD</a></p>

> [!IMPORTANT]
> TokenBridge is under development. The Rust implementation is in this repository; live provider and Codex integration, sandbox runtime and measured savings remain unverified.

## Why TokenBridge?

AI coding agents can spend substantial context on repetitive implementation work. TokenBridge aims to let a primary agent retain architectural control while delegating bounded coding tasks to external models through a local Rust-native MCP server.

The goal is lower primary-model token usage, not zero token consumption. External inference may have quotas, costs and data-handling restrictions.

## Architecture

![Proposed architecture: Codex delegates through a Rust MCP bridge to Nemotron; patches are applied and tested locally, with compact results returned to Codex.](assets/architecture.svg)

The proposed workflow:

1. Codex defines a task and its acceptance criteria.
2. TokenBridge selects an authorized provider and sends only the necessary context.
3. The external model proposes code changes.
4. TokenBridge validates and applies approved patches in an isolated workspace, then runs authorized tests.
5. The primary agent receives concise diagnostics, usage metrics and review information.

## Implementation and verification status

[![Rust checks](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml/badge.svg?branch=main)](https://github.com/KeygenLTD/TokenBridge/actions/workflows/rust.yml)

The following results were confirmed in [CI run #7](https://github.com/KeygenLTD/TokenBridge/actions/runs/47353391274). The badge above tracks newer runs.

| Component | Status |
| --- | --- |
| Rust compilation | Passed |
| MCP stdio protocol and authorization checks | Passed |
| Restricted patch path validation | Passed |
| Persistent daily request quota | Passed |
| Git worktree patch application | Passed; original source remained unchanged |
| Docker offline compilation | Passed for the integration fixture |
| Docker test executable | Failed in run #7: permission denied; executable tmpfs option corrected, awaiting retest |
| NVIDIA and optional OpenAI adapters | Implemented; live API calls not verified |
| Parallel task delegation and overlap detection | Implemented; live verification pending |
| Codex end-to-end and token savings | Not yet verified |

## Design goals

| Capability | Intended approach |
| --- | --- |
| Rust-native core | No required Python or Node.js runtime for the bridge |
| Agent integration | Local MCP server; Codex first, Claude Code compatibility later |
| External inference | NVIDIA Nemotron first; additional providers through adapters |
| Cost control | Provider quotas, budgets, rate limits and explicit paid fallback policy |
| Workspace isolation | Scoped paths, Git worktrees, validated patches and controlled commands |
| Observability | Token accounting, latency, errors and task outcomes |
| Parallel execution | Independent tasks with conflict detection |
| Privacy | Explicit provider authorization and minimum necessary context |

## Roadmap

- [x] Rust core compilation and MCP stdio protocol / authorization tests
- [ ] NVIDIA provider adapter and live API validation
- [ ] Scoped repository context and secret filtering
- [x] Restricted patch-path validation and Git worktree integration test
- [ ] Complete sandbox runtime verification
- [ ] Real compilation, test execution and diagnostics
- [ ] Codex end-to-end integration
- [ ] Token, latency and cost measurement against a direct-agent baseline
- [x] Persistent daily request quota test
- [ ] Live multi-provider routing and parallel task validation
- [ ] Security review and first release

## Security model

External model output is untrusted. The bridge must enforce workspace boundaries, prevent secret leakage, restrict network and command access, and require authorization for destructive operations. Provider credentials must never be committed. Private source code must not be transmitted without an authorized provider policy.

## Getting started

### Build and test

```bash
git clone https://github.com/KeygenLTD/TokenBridge.git
cd TokenBridge
cargo build --release
cargo test --all-targets
```

Rust 1.89+ (current stable recommended) and Git are required. The repository is private; cloning requires access. Linux, Docker and GNU timeout are required for the sandbox runner. The container integration test executes when TOKENBRIDGE_CI_TEST_IMAGE is configured.

Configure a local MCP server using the built executable, TOKENBRIDGE_ROOT, the authorized provider's exact model ID and a securely supplied API key. See [full setup and environment variables](docs/development.md). No credentials are required for the offline protocol tests.

### MCP tools

| Tool | Action |
| --- | --- |
| delegate_code | Request one bounded coding task |
| delegate_batch | Request up to four independent tasks concurrently |
| stage_patch | Apply an approved patch to a detached Git worktree |
| test_worktree | Compile and test the worktree in an offline Docker container |

No automatic main-branch merge or paid provider fallback.

## License & ownership

[GNU General Public License v3.0](LICENSE). A project by [Keygen LTD](https://keygen.ltd).

<p align="center"><sub>Built around a simple idea: use the right model for the right task.</sub></p>
