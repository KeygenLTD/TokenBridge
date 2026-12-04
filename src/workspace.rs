use anyhow::{Context, Result, ensure};
use std::{path::{Path, PathBuf, Component}, io::Read};
const MAX_BYTES: usize = 128 * 1024;
pub struct Workspace { root: PathBuf }
pub fn reject_sensitive(data:&str)->Result<()> {
    let lower=data.to_lowercase();
    ensure!(!["private key","api_key","apikey","password","secret","bearer ","sk-proj-","nvapi-","ghp_","github_pat_"].iter().any(|s|lower.contains(s)), "potential secret; refusing transfer");
    Ok(())
}
impl Workspace {
    pub fn new(root: &Path) -> Result<Self> { Ok(Self { root: root.canonicalize()? }) }
    pub fn context(&self, files: &[String]) -> Result<String> {
        ensure!(files.len() <= 24, "too many files");
        let mut result = String::new();
        for name in files {
            let path = Path::new(name);
            ensure!(path.components().all(|c| matches!(c, Component::Normal(_))), "invalid path");
            ensure!(path.components().all(|c| { let s=c.as_os_str().to_string_lossy().to_lowercase(); !s.starts_with('.') && !["target","node_modules","secrets","credentials"].contains(&s.as_str()) }), "restricted path");
            ensure!(matches!(path.extension().and_then(|s|s.to_str()),Some("rs"|"toml"|"md"|"json"|"txt")), "file type not allowed");
            let mut cursor=self.root.clone();
            for part in path.components(){cursor.push(part.as_os_str());ensure!(!std::fs::symlink_metadata(&cursor)?.file_type().is_symlink(),"symlink refused");}
            let full = cursor.canonicalize().context("file not found")?;
            ensure!(full.starts_with(&self.root) && full.is_file(), "outside workspace");
            let mut data = String::new();
            std::fs::File::open(full)?.take((MAX_BYTES+1) as u64).read_to_string(&mut data)?;
            reject_sensitive(&data)?;
            ensure!(result.len()+data.len()+name.len()+16 <= MAX_BYTES,"context limit");
            result.push_str(&format!("\n--- {name} ---\n{data}\n"));
        }
        Ok(result)
    }
}
