use anyhow::{Result, ensure, Context};
use std::{path::{Path,PathBuf},process::{Command,Stdio},io::Write};
use serde_json::{Value,json};

fn git(root:&Path,args:&[&str])->Result<String>{
    let o=Command::new("git").current_dir(root).args(args).env("GIT_TERMINAL_PROMPT","0").output()?;
    ensure!(o.status.success(),"git failed: {}",String::from_utf8_lossy(&o.stderr));
    Ok(String::from_utf8_lossy(&o.stdout).trim().to_owned())
}
fn apply(root:&Path,patch:&str,check:bool)->Result<()>{
    let mut cmd=Command::new("git");
    cmd.current_dir(root).args(["-c","core.hooksPath=/dev/null","apply","--whitespace=error"]);
    if check {cmd.arg("--check");}
    let mut child=cmd.arg("-").stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
    child.stdin.take().context("missing stdin")?.write_all(patch.as_bytes())?;
    let o=child.wait_with_output()?;
    ensure!(o.status.success(),"patch rejected: {}",String::from_utf8_lossy(&o.stderr));
    Ok(())
}
fn valid_path(p:&str)->bool{
    p.starts_with("src/") && p.ends_with(".rs") && p.split('/').all(|s|!s.is_empty()&&!s.starts_with('.')&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'||b==b'.'))
}
pub fn validate(patch:&str)->Result<()>{
    ensure!(!patch.is_empty()&&patch.len()<=256*1024&&patch.starts_with("diff --git "),"expected bounded unified git diff");
    let mut header:Option<(&str,&str)>=None;
    for line in patch.lines(){
        if let Some(rest)=line.strip_prefix("diff --git "){
            let (a,b)=rest.split_once(' ').context("invalid diff header")?;
            let a=a.strip_prefix("a/").context("invalid old path")?;
            let b=b.strip_prefix("b/").context("invalid new path")?;
            ensure!(a==b&&valid_path(a),"only regular Rust source changes permitted");
            header=Some((a,b));
        }else if let Some(path)=line.strip_prefix("--- "){
            let (a,_)=header.context("missing diff header")?;
            ensure!(path=="/dev/null"||path.strip_prefix("a/")==Some(a),"old path mismatch");
        }else if let Some(path)=line.strip_prefix("+++ "){
            let (_,b)=header.context("missing diff header")?;
            ensure!(path=="/dev/null"||path.strip_prefix("b/")==Some(b),"new path mismatch");
        }else if line.starts_with("new file mode ")||line.starts_with("deleted file mode "){
            ensure!(line.ends_with("100644"),"only regular files allowed");
        }else if line.starts_with("old mode ")||line.starts_with("new mode ")||line.starts_with("rename ")||line.starts_with("copy ")||line.starts_with("GIT binary patch")||line.starts_with("Binary files "){
            anyhow::bail!("unsupported patch metadata");
        }else if line.starts_with("index "){
            if let Some(mode)=line.split_whitespace().nth(2){ensure!(mode=="100644","unsupported file mode");}
        }
    }
    Ok(())
}
pub fn stage(root:&Path,patch:&str)->Result<Value>{
    validate(patch)?;
    let base=git(root,&["rev-parse","HEAD"])?;
    let parent=std::env::var("TOKENBRIDGE_WORKTREES").context("configure an external worktree directory")?;
    let parent=PathBuf::from(parent).canonicalize()?;
    ensure!(!parent.starts_with(root.canonicalize()?),"worktree directory must be outside repository");
    let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
    let path=parent.join(format!("tokenbridge-{}-{stamp}",std::process::id()));
    let target=path.to_str().context("invalid worktree path")?;
    git(root,&["-c","core.hooksPath=/dev/null","worktree","add","--detach",target,&base])?;
    let result=(||{apply(&path,patch,true)?;apply(&path,patch,false)?;let status=git(&path,&["status","--short"])?;ensure!(!status.is_empty(),"patch produced no changes");Ok(json!({"workspace":target,"base":base,"status":status,"tests_run":false}))})();
    if result.is_err(){let _=git(root,&["worktree","remove","--force",target]);}
    result
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn restricted_paths(){
        assert!(validate("diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-a\n+b\n").is_ok());
        assert!(validate("diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/Cargo.toml\n").is_err());
        assert!(validate("diff --git a/src/../a.rs b/src/../a.rs\n").is_err());
        assert!(validate("diff --git a/src/a.rs b/src/a.rs\nnew file mode 120000\n").is_err());
    }
}
