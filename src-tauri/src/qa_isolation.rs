//! Explicit QA database binding. No fallback to the normal application data directory.
use std::{fs,path::{Component,Path,PathBuf}};
use serde::Deserialize;
#[derive(Deserialize)] #[serde(deny_unknown_fields)]
struct Config {format:String,database:String,mode:String}
#[cfg_attr(not(feature="isolated-qa"),allow(dead_code))]
pub(crate) struct SessionDirectory(pub PathBuf);
pub(crate) struct Target {pub directory:PathBuf,pub database:PathBuf,pub reopen:bool,pub session:String}
fn check_path(path:&Path)->Result<(),String>{
 if !path.is_absolute() || path.components().any(|p|matches!(p,Component::ParentDir|Component::CurDir)) {return Err("QA_ABSOLUTE_NORMAL_PATH_REQUIRED".into())}
 for parent in path.ancestors(){
  if parent.components().any(|p|p.as_os_str().to_string_lossy().eq_ignore_ascii_case("com.nous.beta")){return Err("QA_PRODUCTION_PATH_FORBIDDEN".into())}
  match fs::symlink_metadata(parent){
   Ok(m)=>{
    #[cfg(windows)] {use std::os::windows::fs::MetadataExt;if m.file_attributes()&0x400!=0{return Err("QA_REPARSE_PATH_FORBIDDEN".into())}}
    if m.file_type().is_symlink(){return Err("QA_LINK_PATH_FORBIDDEN".into())}
    if m.is_file() && links(parent)?!=1{return Err("QA_HARDLINK_FORBIDDEN".into())}
   },Err(e) if e.kind()==std::io::ErrorKind::NotFound=>(),Err(_)=>return Err("QA_PATH_UNREADABLE".into())
  }
 }
 Ok(())
}
#[cfg(unix)] fn links(path:&Path)->Result<u64,String>{use std::os::unix::fs::MetadataExt;Ok(fs::metadata(path).map_err(|_|"QA_METADATA_UNAVAILABLE")?.nlink())}
#[cfg(windows)] fn links(path:&Path)->Result<u64,String>{
 use std::os::windows::io::AsRawHandle;
 #[repr(C)] #[derive(Default)] struct Time {low:u32,high:u32}
 #[repr(C)] #[derive(Default)] struct Info {attributes:u32,creation:Time,access:Time,write:Time,volume:u32,size_high:u32,size_low:u32,links:u32,index_high:u32,index_low:u32}
 #[link(name="kernel32")] extern "system" {fn GetFileInformationByHandle(handle:*mut std::ffi::c_void,info:*mut Info)->i32;}
 let file=fs::File::open(path).map_err(|_|"QA_METADATA_UNAVAILABLE")?;let mut info=Info::default();
 if unsafe{GetFileInformationByHandle(file.as_raw_handle(),&mut info)}==0{return Err("QA_METADATA_UNAVAILABLE".into())}Ok(info.links.into())
}
fn check_tree(directory:&Path)->Result<(),String>{
 let mut pending=vec![directory.to_path_buf()];let mut visited=0;
 while let Some(p)=pending.pop(){
  visited+=1;if visited>10000{return Err("QA_SCOPE_TOO_LARGE".into())}
  check_path(&p)?;
  if fs::symlink_metadata(&p).map_err(|_|"QA_PATH_UNREADABLE")?.is_dir(){
   for child in fs::read_dir(&p).map_err(|_|"QA_PATH_UNREADABLE")?{pending.push(child.map_err(|_|"QA_PATH_UNREADABLE")?.path());}
  }
 }
 Ok(())
}
pub(crate) fn resolve(root:&Path,args:&[String])->Result<Target,String>{
 if args.len()<2 || args[0]!="--qa-session" || args[2..].iter().any(|s| !["--qa-size=1920x1080","--qa-size=1366x768","--qa-reduced-motion"].contains(&s.as_str())){return Err("QA_SESSION_REQUIRED_NO_NORMAL_FALLBACK".into())}
 check_path(root)?;let root=root.canonicalize().map_err(|_|"QA_WORKSPACE_MISSING")?;
 let config=PathBuf::from(&args[1]);check_path(&config)?;
 let config=config.canonicalize().map_err(|_|"QA_CONFIG_MISSING")?;
 let base=root.join("work/qa-sessions").canonicalize().map_err(|_|"QA_SCOPE_MISSING")?;
 if !base.starts_with(&root) || config.file_name().and_then(|s|s.to_str())!=Some("qa.json"){return Err("QA_CONFIG_OUTSIDE_SCOPE".into())}
 let directory=config.parent().ok_or("QA_SESSION_MISSING")?.to_path_buf();
 if directory.parent()!=Some(base.as_path()){return Err("QA_CONFIG_OUTSIDE_SCOPE".into())}
 let session=directory.file_name().and_then(|s|s.to_str()).ok_or("QA_SESSION_NAME")?.to_owned();
 if session.len()!=20 || !session.starts_with("session-") || !session[8..].chars().all(|c|c.is_ascii_hexdigit()){return Err("QA_SESSION_NAME".into())}
 check_tree(&directory)?;
 let bytes=fs::read(&config).map_err(|_|"QA_CONFIG_UNREADABLE")?;if bytes.len()>4096{return Err("QA_CONFIG_TOO_LARGE".into())}
 let c:Config=serde_json::from_slice(&bytes).map_err(|_|"QA_CONFIG_INVALID")?;
 if c.format!="NOUS_QA_V1" || c.database!="nous-qa.db" || !["CREATE_NEW","REOPEN"].contains(&c.mode.as_str()){return Err("QA_CONFIG_INVALID".into())}
 let database=directory.join(&c.database);for p in [&database,&directory.join("nous-qa.db-wal"),&directory.join("nous-qa.db-shm"),&directory.join("nous-qa.db-journal")]{check_path(p)?;}
 if (c.mode=="REOPEN")!=database.exists(){return Err("QA_DATABASE_MODE_MISMATCH".into())}
 Ok(Target{directory,database,reopen:c.mode=="REOPEN",session})
}
#[cfg(test)] mod tests {
 use super::*;
 fn fixture()->(PathBuf,PathBuf){let root=std::env::temp_dir().join(format!("nous-qa-{}",std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));let d=root.join("work/qa-sessions/session-123456abcdef");fs::create_dir_all(&d).unwrap();let c=d.join("qa.json");fs::write(&c,r#"{"format":"NOUS_QA_V1","database":"nous-qa.db","mode":"CREATE_NEW"}"#).unwrap();(root,c)}
 fn args(c:&Path)->Vec<String>{vec!["--qa-session".into(),c.to_str().unwrap().into()]}
 #[test] fn omitted_or_wrong_arguments_fail_before_creating_any_database(){let(r,c)=fixture();assert!(resolve(&r,&[]).is_err());assert!(resolve(&r,&["--first-experience-preview".into()]).is_err());assert!(!c.parent().unwrap().join("nous-qa.db").exists());fs::remove_dir_all(r).unwrap();}
 #[test] fn explicit_valid_new_session_is_bound_and_never_opened_during_validation(){let(r,c)=fixture();let t=resolve(&r,&args(&c)).unwrap();assert_eq!(t.database,c.parent().unwrap().canonicalize().unwrap().join("nous-qa.db"));assert!(!t.database.exists());fs::remove_dir_all(r).unwrap();}
 #[test] fn outside_beta_alias_and_bad_modes_are_refused(){let(r,c)=fixture();let beta=r.join("com.nous.beta");fs::create_dir(&beta).unwrap();let p=beta.join("qa.json");fs::copy(&c,&p).unwrap();assert!(resolve(&r,&args(&p)).is_err());fs::write(&c,r#"{"format":"NOUS_QA_V1","database":"../../com.nous.beta/nous.db","mode":"REOPEN"}"#).unwrap();assert!(resolve(&r,&args(&c)).is_err());fs::remove_dir_all(r).unwrap();}
 #[test] fn hardlinked_config_or_database_is_refused_without_writing_target(){let(r,c)=fixture();let original=r.join("synthetic-owner-file");fs::write(&original,b"untouched synthetic").unwrap();let db=c.parent().unwrap().join("nous-qa.db");fs::hard_link(&original,&db).unwrap();assert!(resolve(&r,&args(&c)).is_err());assert_eq!(fs::read(&original).unwrap(),b"untouched synthetic");fs::remove_file(&db).unwrap();fs::remove_file(&c).unwrap();fs::hard_link(&original,&c).unwrap();assert!(resolve(&r,&args(&c)).is_err());fs::remove_dir_all(r).unwrap();}
 #[test] fn symlink_or_junction_session_is_refused(){let(r,c)=fixture();let alias=r.join("work/qa-sessions/session-abcdef123456");
  #[cfg(unix)] std::os::unix::fs::symlink(c.parent().unwrap(),&alias).unwrap();
  #[cfg(windows)] {use std::os::windows::process::CommandExt;let out=std::process::Command::new("cmd").args(["/C","mklink","/J"]).arg(alias.to_string_lossy().replace('/',std::path::MAIN_SEPARATOR_STR)).arg(c.parent().unwrap().to_string_lossy().replace('/',std::path::MAIN_SEPARATOR_STR)).creation_flags(0x08000000).output().unwrap();assert!(out.status.success(),"{}",String::from_utf8_lossy(&out.stderr));}
  assert!(resolve(&r,&args(&alias.join("qa.json"))).is_err());
  #[cfg(windows)] fs::remove_dir(&alias).unwrap();#[cfg(unix)] fs::remove_file(&alias).unwrap();fs::remove_dir_all(r).unwrap();
 }
 #[test] fn auxiliary_output_or_journal_aliases_are_refused_before_writes(){let(r,c)=fixture();let original=r.join("synthetic-protected-file");fs::write(&original,b"unchanged").unwrap();for name in ["isolation.json","window.json","nous-qa.db-wal","nous-qa.db-shm","nous-qa.db-journal"]{let alias=c.parent().unwrap().join(name);fs::hard_link(&original,&alias).unwrap();assert!(resolve(&r,&args(&c)).is_err());assert_eq!(fs::read(&original).unwrap(),b"unchanged");fs::remove_file(alias).unwrap();}fs::remove_dir_all(r).unwrap();}

}
