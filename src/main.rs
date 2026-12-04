mod provider;
mod patch;
mod runner;
mod workspace;
mod quota;
use anyhow::{Result, ensure};
use serde_json::{Value,json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use std::{collections::HashSet,path::PathBuf};
use tokio::task::JoinSet;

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
            "initialize"=>json!({"jsonrpc":"2.0","id":id,"result":{"protocolVersion":(match msg["params"]["protocolVersion"].as_str(){Some("2025-11-25")=>"2025-11-25",Some("2025-06-18")=>"2025-06-18",Some("2025-03-26")=>"2025-03-26",_=>"2024-11-05"}),"capabilities":{"tools":{}},"serverInfo":{"name":"tokenbridge","version":env!("CARGO_PKG_VERSION")}}}),
            "ping"=>json!({"jsonrpc":"2.0","id":id,"result":{}}),
            "tools/list"=>json!({"jsonrpc":"2.0","id":id,"result":{"tools":[{"name":"delegate_code","description":"Send an authorized bounded coding task to an explicit provider and return a patch; does not modify files.","inputSchema":{"type":"object","properties":{"provider":{"type":"string","enum":["nvidia","openai"]},"task":{"type":"string"},"files":{"type":"array","items":{"type":"string"}},"authorize_external_transfer":{"type":"boolean"}},"required":["task","files","authorize_external_transfer"]}},{"name":"delegate_batch","description":"Run up to four independent coding tasks concurrently; no automatic merge.","inputSchema":{"type":"object","properties":{"authorize_external_transfer":{"type":"boolean"},"tasks":{"type":"array","minItems":1,"maxItems":4,"items":{"type":"object","properties":{"task":{"type":"string"},"provider":{"type":"string","enum":["nvidia","openai"]},"files":{"type":"array","items":{"type":"string"}}},"required":["task","files"]}}},"required":["authorize_external_transfer","tasks"]}},{"name":"stage_patch","description":"Apply a reviewed Rust patch in a detached Git worktree; does not execute code.","inputSchema":{"type":"object","properties":{"patch":{"type":"string"},"approved":{"type":"boolean"}},"required":["patch","approved"]}},{"name":"test_worktree","description":"Run offline Rust tests in a restricted Docker container.","inputSchema":{"type":"object","properties":{"workspace":{"type":"string"},"approved":{"type":"boolean"}},"required":["workspace","approved"]}}]}}),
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
                    let name=msg["params"]["name"].as_str().unwrap_or("");
                    ensure!(matches!(name,"delegate_code"|"delegate_batch"),"unknown tool");
                    ensure!(a["authorize_external_transfer"]==true && std::env::var("TOKENBRIDGE_ALLOW_EXTERNAL").as_deref()==Ok("1"),"external transfer not authorized");
                    let tasks=if name=="delegate_batch"{a["tasks"].as_array().ok_or_else(||anyhow::anyhow!("missing tasks"))?.clone()}else{vec![a.clone()]};
                    ensure!(!tasks.is_empty()&&tasks.len()<=4,"invalid batch size");
                    let count=tasks.len() as u64;
                    ensure!(calls.checked_add(count).is_some_and(|n|n<=limit),"session request limit reached");
                    let mut prepared=Vec::new();
                    let mut seen=HashSet::new();
                    for t in tasks{
                        let task=t["task"].as_str().unwrap_or("");
                        ensure!(!task.is_empty()&&task.len()<=8192,"invalid task length");
                        workspace::reject_sensitive(task)?;
                        let paths:Vec<String>=serde_json::from_value(t["files"].clone())?;
                        for path in &paths{
                            ensure!(seen.insert(path.clone()),"duplicate or overlapping input file");
                        }
                        let context=workspace.context(&paths)?;
                        let provider=provider::Provider::from_env(t["provider"].as_str().unwrap_or("nvidia"))?;
                        prepared.push((task.to_owned(),context,provider));
                    }
                    let ledger=PathBuf::from(std::env::var("TOKENBRIDGE_QUOTA_FILE").map_err(|_|anyhow::anyhow!("TOKENBRIDGE_QUOTA_FILE is required"))?);
                    ensure!(ledger.is_absolute(),"quota path must be absolute");
                    let daily_limit=std::env::var("TOKENBRIDGE_DAILY_CALLS").ok().map(|s|s.parse::<u64>()).transpose()?.unwrap_or(20);
                    let daily_used=quota::reserve(&ledger,daily_limit,count)?;
                    calls+=count;
                    let mut jobs=JoinSet::new();
                    for (index,(task,context,provider)) in prepared.into_iter().enumerate(){
                        jobs.spawn(async move{
                            let result=provider.complete(&task,&context).await;
                            (index,match result{Ok(v)=>v,Err(e)=>json!({"error":e.to_string()})})
                        });
                    }
                    let mut results=vec![Value::Null;count as usize];
                    while let Some(done)=jobs.join_next().await{let (index,value)=done?;results[index]=value;}
                    if name=="delegate_code"{
                        let mut v=results.remove(0);
                        if let Some(error)=v["error"].as_str(){anyhow::bail!("{error}");}
                        v["session_calls"]=json!(calls);v["daily_calls"]=json!(daily_used);
                        Ok(v)
                    }else{
                        let mut targets=HashSet::new();let mut conflict=false;
                        for v in &results{
                            if let Some(diff)=v["patch"].as_str(){
                                for l in diff.lines().filter(|l|l.starts_with("diff --git ")){
                                    if let Some(path)=l.split_whitespace().nth(2){if !targets.insert(path.to_owned()){conflict=true;}}
                                }
                            }
                        }
                        Ok(json!({"results":results,"patch_conflict":conflict,"session_calls":calls,"daily_calls":daily_used}))
                    }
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
