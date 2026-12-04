use std::{io::Write,process::{Command,Stdio}};
use serde_json::{Value,json};
#[test]
fn stdio_protocol_and_authorization(){
    let mut child=Command::new(env!("CARGO_BIN_EXE_tokenbridge"))
        .env("TOKENBRIDGE_ROOT",env!("CARGO_MANIFEST_DIR"))
        .env_remove("TOKENBRIDGE_ALLOW_EXTERNAL").env_remove("TOKENBRIDGE_ALLOW_PATCH").env_remove("TOKENBRIDGE_ALLOW_TEST")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut input=child.stdin.take().unwrap();
    for value in [
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25"}}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"delegate_code","arguments":{"task":"test","files":[],"authorize_external_transfer":true}}}),
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"stage_patch","arguments":{"patch":"invalid","approved":true}}}),
        json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"test_worktree","arguments":{"workspace":"/tmp","approved":true}}}),
        json!({"jsonrpc":"2.0","id":6,"method":"unknown"})
    ]{writeln!(input,"{value}").unwrap();}
    drop(input);
    let out=child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies:Vec<Value>=String::from_utf8(out.stdout).unwrap().lines().map(|s|serde_json::from_str(s).unwrap()).collect();
    assert_eq!(replies.len(),6);
    assert_eq!(replies[0]["result"]["protocolVersion"],"2025-11-25");
    assert_eq!(replies[1]["result"]["tools"].as_array().unwrap().len(),4);
    for reply in &replies[2..5]{assert_eq!(reply["result"]["isError"],true);}
    assert_eq!(replies[5]["error"]["code"],-32601);
}
