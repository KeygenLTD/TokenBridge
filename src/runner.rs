use anyhow::{Result,ensure,Context};
use serde_json::{Value,json};
use std::{path::Path,process::{Command,Stdio}};
pub fn test(path:&Path)->Result<Value>{
    let path=path.canonicalize()?;
    let parent=std::path::PathBuf::from(std::env::var("TOKENBRIDGE_WORKTREES")?).canonicalize()?;
    ensure!(path.parent()==Some(parent.as_path()) && path.file_name().and_then(|s|s.to_str()).is_some_and(|s|s.starts_with("tokenbridge-")),"invalid worktree");
    let image=std::env::var("TOKENBRIDGE_TEST_IMAGE").context("configure a trusted preloaded Rust container image by digest")?;
    ensure!(image.contains("@sha256:"),"image must be pinned by digest");
    let mount=format!("{}:/src:ro",path.display());
    let output=Command::new("timeout").args(["--kill-after=10s","180s","docker","run","--rm","--pull=never","--network=none","--read-only","--cap-drop=ALL","--security-opt=no-new-privileges","--pids-limit=128","--memory=2g","--cpus=2","--user=65534:65534","--tmpfs","/tmp:rw,nosuid,nodev,size=512m","-e","CARGO_TARGET_DIR=/tmp/target","-e","HOME=/tmp","-v",&mount,"-w","/src",&image,"cargo","test","--offline","--locked"]).stdin(Stdio::null()).output()?;
    let tail=|b:&[u8]|String::from_utf8_lossy(&b[b.len().saturating_sub(8192)..]).into_owned();
    Ok(json!({"success":output.status.success(),"exit_code":output.status.code(),"stdout":tail(&output.stdout),"stderr":tail(&output.stderr)}))
}
