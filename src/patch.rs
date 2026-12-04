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
pub fn stage(root:&Path,patch:&str)->Result<Value>{
    ensure!(patch.len()<=256*1024 && patch.starts_with("diff --git "),"expected bounded unified git diff");
    ensure!(!patch.contains("GIT binary patch")&&!patch.contains("120000")&&!patch.contains("160000"),"unsupported patch type");
    for line in patch.lines().filter(|l|l.starts_with("diff --git ")){
        let paths:Vec<_>=line.split_whitespace().collect();
        ensure!(paths.len()==4,"unsupported path syntax");
        for p in &paths[2..]{
            let p=p.strip_prefix("a/").or_else(||p.strip_prefix("b/")).context("invalid patch path")?;
            ensure!(p.starts_with("src/")&&p.ends_with(".rs")&&p.split('/').all(|x|!x.is_empty()&&!x.starts_with('.')),"only Rust source patches permitted");
        }
    }
    let base=git(root,&["rev-parse","HEAD"])?;
    let parent=std::env::var("TOKENBRIDGE_WORKTREES").context("configure an external worktree directory")?;
    let parent=PathBuf::from(parent).canonicalize()?;
    ensure!(!parent.starts_with(root.canonicalize()?),"worktree directory must be outside repository");
    let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
    let path=parent.join(format!("tokenbridge-{}-{stamp}",std::process::id()));
    let target=path.to_str().context("invalid worktree path")?;
    git(root,&["-c","core.hooksPath=/dev/null","worktree","add","--detach",target,&base])?;
    let result=(||{apply(&path,patch,true)?;apply(&path,patch,false)?;let status=git(&path,&["status","--short"])?;Ok(json!({"workspace":target,"base":base,"status":status,"tests_run":false}))})();
    if result.is_err(){let _=git(root,&["worktree","remove","--force",target]);}
    result
}
