use anyhow::{Context, Result, ensure};
use std::{fs::OpenOptions, io::{Read, Write}, path::Path, time::{SystemTime, UNIX_EPOCH}};
pub fn reserve(path:&Path, limit:u64, count:u64)->Result<u64>{
    ensure!(count>0 && limit>0,"invalid quota");
    let day=SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs()/86400;
    let mut f=OpenOptions::new().create(true).read(true).append(true).open(path).context("cannot open quota ledger")?;
    f.lock()?;
    ensure!(f.metadata()?.len()<=4*1024*1024,"quota ledger needs rotation");
    let mut data=String::new();
    f.read_to_string(&mut data)?;
    let mut used=0u64;
    for line in data.lines(){
        let (d,n)=line.split_once(' ').context("invalid quota ledger")?;
        let d=d.parse::<u64>()?;
        let n=n.parse::<u64>()?;
        if d==day {used=used.checked_add(n).context("quota overflow")?;}
    }
    let next=used.checked_add(count).context("quota overflow")?;
    ensure!(next<=limit,"daily request quota reached");
    writeln!(f,"{day} {count}")?;
    f.sync_data()?;
    Ok(next)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persistent_limit(){
        let path=std::env::temp_dir().join(format!("tokenbridge-quota-{}-{}",std::process::id(),SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        assert_eq!(reserve(&path,2,1).unwrap(),1);
        assert_eq!(reserve(&path,2,1).unwrap(),2);
        assert!(reserve(&path,2,1).is_err());
        std::fs::remove_file(path).unwrap();
    }
}
