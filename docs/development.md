# Development and verification

Build with stable Rust 1.89 or later: cargo build --release. Run cargo test for protocol and quota tests.

Configure the local MCP process:
- TOKENBRIDGE_ROOT: trusted Git repository.
- TOKENBRIDGE_ALLOW_EXTERNAL=1: permits sending selected source and task data. Review provider privacy policies first; the heuristic secret filter is not a guarantee.
- NVIDIA_API_KEY and TOKENBRIDGE_MODEL: secure local environment and exact published model ID.
- TOKENBRIDGE_QUOTA_FILE: absolute path to a private local request ledger outside the repository; parent directory must exist. Daily UTC cap TOKENBRIDGE_DAILY_CALLS (default 20); per-process cap TOKENBRIDGE_MAX_CALLS (default 10). Reservations count failed requests. This is a request cap, not a monetary limit.
- Optional OpenAI adapter: TOKENBRIDGE_ALLOW_PAID=1, OPENAI_API_KEY, TOKENBRIDGE_OPENAI_MODEL. Explicit provider selection only, no automatic paid fallback.
- TOKENBRIDGE_ALLOW_PATCH=1 and TOKENBRIDGE_WORKTREES: existing private directory outside the trusted repository. stage_patch creates a detached worktree from HEAD, not uncommitted edits.
- TOKENBRIDGE_ALLOW_TEST=1 and TOKENBRIDGE_TEST_IMAGE: trusted preloaded Docker image pinned by digest, with Rust and all target dependencies cached; target must contain Cargo.lock. Linux Docker and GNU timeout required. Docker isolation is not a proof of safety; run only on a dedicated trusted host.

Register the compiled tokenbridge binary in Codex as a local stdio MCP server with the environment configured above. Do not put API keys in repository files or agent prompts.

Tools: delegate_code returns a patch and actual provider-reported usage; delegate_batch runs up to four requests concurrently and reports output path overlaps; stage_patch applies reviewed regular Rust source changes in a separate worktree; test_worktree executes cargo test offline in the configured container. Review the returned patch and test output before manually integrating it into the main branch. No automatic merge or paid fallback.

The local operator's explicit configuration is the authorization boundary; a boolean supplied by an agent is not human consent on its own.

Verification still required: actual NVIDIA and OpenAI requests with authorized credentials, Codex client end-to-end, Docker sandbox runtime, comprehensive security review, and measured baseline token/cost savings. Provider usage is not Codex usage. No savings claim or release readiness is asserted.

## Sandbox execution note

The scratch tmpfs is explicitly executable (exec) so Cargo can run compiled test binaries. It remains size-limited, nosuid and nodev; network and capabilities remain restricted and the source mount remains read-only. CI run #7 proved compilation and patch staging but failed on execution before this correction.
