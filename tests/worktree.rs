use std::{fs,io::Write,path::{Path,PathBuf},process::{Command,Stdio},time::{SystemTime,UNIX_EPOCH}};
use serde_json::{Value,json};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}
}
fn git(root:&Path,args:&[&str]){
    let out=Command::new("git").current_dir(root).args(args).output().unwrap();
    assert!(out.status.success(),"git failed: {}",String::from_utf8_lossy(&out.stderr));
}
fn call(root:&Path,worktrees:&Path,tool:&str,args:Value,image:Option<&str>)->Value{
    let mut cmd=Command::new(env!("CARGO_BIN_EXE_tokenbridge"));
    cmd.env("TOKENBRIDGE_ROOT",root).env("TOKENBRIDGE_WORKTREES",worktrees)
        .env("TOKENBRIDGE_ALLOW_PATCH","1").env("TOKENBRIDGE_ALLOW_TEST","1")
        .env_remove("TOKENBRIDGE_ALLOW_EXTERNAL").stdin(Stdio::piped()).stdout(Stdio::piped());
    if let Some(image)=image{cmd.env("TOKENBRIDGE_TEST_IMAGE",image);}
    let mut child=cmd.spawn().unwrap();
    let mut stdin=child.stdin.take().unwrap();
    writeln!(stdin,"{}",json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":tool,"arguments":args}})).unwrap();
    drop(stdin);
    let output=child.wait_with_output().unwrap();
    assert!(output.status.success());
    let reply:Value=serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(reply["result"]["isError"],false,"{reply}");
    serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap()
}
#[test]
fn apply_patch_and_optional_container_test(){
    let temp=Fixture(std::env::temp_dir().join(format!("tokenbridge-integration-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos())));
    let root=temp.0.join("repo");
    let worktrees=temp.0.join("worktrees");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(&worktrees).unwrap();
    fs::write(root.join("Cargo.toml"),"[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
    fs::write(root.join("Cargo.lock"),"version = 4\n\n[[package]]\nname = \"fixture\"\nversion = \"0.1.0\"\n").unwrap();
    fs::write(root.join("src/lib.rs"),"pub fn answer() -> u32 { 1 }\n#[test]\nfn check() { assert_eq!(answer(), 42); }\n").unwrap();
    git(&root,&["init","-q"]);
    git(&root,&["add","."]);
    git(&root,&["-c","user.name=TokenBridge test","-c","user.email=test@example.invalid","commit","-qm","fixture"]);
    let patch="diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,3 +1,3 @@\n-pub fn answer() -> u32 { 1 }\n+pub fn answer() -> u32 { 42 }\n #[test]\n fn check() { assert_eq!(answer(), 42); }\n";
    let result=call(&root,&worktrees,"stage_patch",json!({"patch":patch,"approved":true}),None);
    let path=PathBuf::from(result["workspace"].as_str().unwrap());
    assert!(path.starts_with(&worktrees));
    assert!(fs::read_to_string(path.join("src/lib.rs")).unwrap().contains("u32 { 42 }"));
    assert!(fs::read_to_string(root.join("src/lib.rs")).unwrap().contains("u32 { 1 }"));
    if let Ok(image)=std::env::var("TOKENBRIDGE_CI_TEST_IMAGE"){
        let result=call(&root,&worktrees,"test_worktree",json!({"workspace":path,"approved":true}),Some(&image));
        assert_eq!(result["success"],true,"{result}");
        assert!(result["stdout"].as_str().unwrap().contains("1 passed"),"{result}");
    }
}
