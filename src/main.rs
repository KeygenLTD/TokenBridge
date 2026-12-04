mod provider;
mod patch;
mod runner;
mod workspace;
use anyhow::{Result, ensure};
use serde_json::{Value,json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    let root=std::env::var("TOKENBRIDGE_ROOT")?;
    let workspace=workspace::Workspace::new(std::path::Path::new(&root))?;
    let mut lines=BufReader::new(tokio::io::stdin()).lines();
    let mut out=tokio::io::stdout();
    let mut calls=0u64;
    let limit=std::env::var("TOKENBRIDGE_MAX_CALLS").ok().map(|s|s.parse::<u64>()).transpose()?.unwrap_or(10);
    while let Some(line)=lines.next_line().await? {
        let msg:Value=match serde_json::from_str(&line){Ok(v)=>v,Err(_)=>{out.write_all(b"{\"jsonrpc\":\"2.0\",\"id\":null,\"error\":{\"code\":-32700,\"message\":\"Parse error\"}}\n").await?;out.flush().await?;continue;}};
        let Some(id)=msg.get("id") else {continue};
        let method=msg["method"].as_str().unwrap_or("");
        let response=match method {
            "initialize"=>json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"tokenbridge","version":env!("CARGO_PKG_VERSION")}}}),
            "ping"=>json!({"jsonrpc":"2.0","id":id,"result":{}}),
            "tools/list"=>json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"delegate_code","description":"Send an authorized bounded coding task to NVIDIA and return a proposed patch; does not modify files.","inputSchema":{"type":"object","properties":{"task":{"type":"string"},"files":{"type":"array","items":{"type":"string"}},"authorize_external_transfer":{"type":"boolean"}},"required":["task","files","authorize_external_transfer"]}},{"name":"stage_patch","description":"Apply a reviewed Rust patch in a detached Git worktree; does not execute code.","inputSchema":{"type":"object","properties":{"patch":{"type":"string"},"approved":{"type":"boolean"}},"required":["patch","approved"]}},{"name":"test_worktree","description":"Run offline Rust tests in a restricted Docker container.","inputSchema":{"type":"object","properties":{"workspace":{"type":"string"},"approved":{"type":"boolean"}},"required":["workspace","approved"]}}]}}),
            "tools/call"=>{
                let result:Result<Value>=async {
                    let a=&msg["params"]["arguments"];
                    if msg["params"]["name"]=="test_worktree" {
                        ensure!(a["approved"]==true && std::env::var("TOKENBRIDGE_ALLOW_TEST").as_deref()==Ok("1"),"test execution not authorized");
                        let path=a["workspace"].as_str().ok_or_else(||anyhow::anyhow!("missing workspace"))?;
                        return runner::test(std::path::Path::new(path));
                    }
                    if msg["params"]["name"]=="stage_patch" {
                        ensure!(a["approved"]==true && std::env::var("TOKENBRIDGE_ALLOW_PATCH").as_deref()==Ok("1"),"patch application not authorized");
                        let diff=a["patch"].as_str().ok_or_else(||anyhow::anyhow!("missing patch"))?;
                        return patch::stage(std::path::Path::new(&root),diff);
                    }
                    ensure!(msg["params"]["name"]=="delegate_code","unknown tool");
                    ensure!(a["authorize_external_transfer"]==true && std::env::var("TOKENBRIDGE_ALLOW_EXTERNAL").as_deref()==Ok("1"),"external transfer not authorized");
                    let task=a["task"].as_str().unwrap_or("");
                    ensure!(!task.is_empty() && task.len()<=8192,"invalid task length");
                    let files:Vec<String>=serde_json::from_value(a["files"].clone())?;
                    let context=workspace.context(&files)?;
                    ensure!(calls<limit,"session request limit reached");
                    let provider=provider::Provider::from_env()?;
                    calls+=1;
                    let start=Instant::now();
                    let mut result=provider.complete(task,&context).await?;
                    result["elapsed_ms"]=json!(start.elapsed().as_millis());
                    result["session_calls"]=json!(calls);
                    Ok(result)
                }.await;
                let (body,error)=match result {Ok(v)=>(v.to_string(),false),Err(e)=>(e.to_string(),true)};
                json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":body}],"isError":error}})
            },
            _=>json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}})
        };
        out.write_all(response.to_string().as_bytes()).await?;
        out.write_all(b"\n").await?;out.flush().await?;
    }
    Ok(())
}
