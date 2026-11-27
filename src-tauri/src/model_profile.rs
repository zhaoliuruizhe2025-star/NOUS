//! Device assets only: never a source, transcript, database path or inference result.
use crate::semantic_provider::{LocalSemanticProvider, Snapshot};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path,PathBuf}};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

#[derive(Clone,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct ModelProfile {
    version:u8, pub runtime_path:PathBuf, pub model_path:PathBuf,
    backend:String, context:u32, pub automatic:bool,
}
#[derive(Serialize)]
#[serde(rename_all="camelCase")]
pub(crate) struct ProfileView { profile:Option<ModelProfile>, candidate:Option<ModelProfile>, preview:bool, snapshot:Snapshot }
#[cfg(any(debug_assertions, test))]
fn candidate_at(root:&Path)->Option<ModelProfile>{
    #[cfg(not(windows))] { let _ = root; return None; }
    #[cfg(windows)] {
    let runtime_path=root.join("experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe");
    let model_path=root.join("experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf");
    (runtime_path.is_file()&&model_path.is_file()).then_some(ModelProfile{version:1,runtime_path,model_path,backend:"CUDA".into(),context:4096,automatic:true})
    }
}
fn backend() -> &'static str { if cfg!(target_os="macos") { "Metal" } else { "CUDA" } }
#[cfg(debug_assertions)]
fn workspace()->PathBuf{PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()}
fn workspace_candidate() -> Option<ModelProfile> {
    #[cfg(debug_assertions)]
    { candidate_at(&workspace()) }
    #[cfg(not(debug_assertions))]
    { None }
}
fn paths(app:&tauri::AppHandle)->Result<(PathBuf,Option<PathBuf>,bool),String>{
    #[cfg(feature="isolated-qa")]
    if app.config().identifier=="com.nous.isolated-qa" {
        let session=app.try_state::<crate::qa_isolation::SessionDirectory>().ok_or("QA session missing")?;
        return Ok((session.0.join("model-profile-v1.json"),None,true));
    }
    let shared=app.path().local_data_dir().map_err(|_|"Profile directory unavailable")?.join("NOUS").join("local-model-profile-v1.json");
    #[cfg(debug_assertions)]
    if app.config().identifier=="com.nous.local-ai-setup-preview" {
        return Ok((workspace().join("work/local-ai-setup-preview/model-profile-v1.json"),None,true));
    }
    #[cfg(debug_assertions)]
    if app.config().identifier=="com.nous.first-experience-preview" {
        // Preview may read the confirmed device profile; all preview changes stay here.
        return Ok((workspace().join("work/first-experience-preview/model-profile-v1.json"),Some(shared),true));
    }
    if app.config().identifier!="com.nous.beta" {
        // Each development/validation app owns its settings. It may initially
        // read the confirmed legacy device assets, but never writes Beta's file.
        Ok((app.path().app_local_data_dir().map_err(|_|"Profile directory unavailable")?.join("local-model-profile-v1.json"),Some(shared),false))
    }else{Ok((shared,None,false))}
}
fn read(path:&Path)->Result<Option<ModelProfile>,String>{
    if !path.exists(){return Ok(None)}
    let bytes=fs::read(path).map_err(|_|"Profile cannot be read")?;
    if bytes.len()>16384{return Err("Invalid profile".into())}
    let profile:ModelProfile=serde_json::from_slice(&bytes).map_err(|_|"Invalid profile")?;
    if profile.version!=1||profile.backend!=backend()||profile.context!=4096{return Err("Unsupported profile".into())}
    Ok(Some(profile))
}
fn load(app:&tauri::AppHandle)->Result<Option<ModelProfile>,String>{let(p,f,_)=paths(app)?;if p.exists(){read(&p)}else if let Some(f)=f{read(&f)}else{Ok(None)}}
fn write(path:&Path,profile:&ModelProfile)->Result<(),String>{
    fs::create_dir_all(path.parent().ok_or("Invalid profile directory")?).map_err(|_|"Profile directory unavailable")?;
    let tmp=path.with_extension("json.pending");
    fs::write(&tmp,serde_json::to_vec_pretty(profile).map_err(|_|"Invalid profile")?).map_err(|_|"Profile save failed")?;
    fs::rename(tmp,path).map_err(|_|"Profile commit failed".into())
}
#[tauri::command]
pub(crate) async fn local_model_profile(app:tauri::AppHandle,restore:bool)->Result<ProfileView,String>{
    let profile=load(&app)?;
    if restore {if let Some(p)=&profile { app.state::<LocalSemanticProvider>().configure(p.runtime_path.clone(),p.model_path.clone())?; }}
    Ok(ProfileView{profile,candidate:workspace_candidate(),preview:paths(&app)?.2,snapshot:app.state::<LocalSemanticProvider>().snapshot()})
}
#[tauri::command]
pub(crate) async fn pick_local_model_file(app:tauri::AppHandle,kind:String)->Result<Option<PathBuf>,String>{
    if kind!="runtime"&&kind!="model"{return Err("Invalid file role".into())}
    tauri::async_runtime::spawn_blocking(move||{
        let known=load(&app)?.or_else(workspace_candidate);
        let runtime=kind=="runtime";
        let mut picker=app.dialog().file().set_title(if runtime{if cfg!(target_os="macos") {"选择 llama-server · 本地模型运行程序"} else {"选择 llama-server.exe · 本地模型运行程序（不是 NOUS.exe）"}}else{"选择 Gemma GGUF · 模型权重"});
        if !runtime { picker=picker.add_filter("GGUF model", &["gguf"]); }
        #[cfg(windows)] if runtime { picker=picker.add_filter("llama.cpp executable", &["exe"]); }
        if let Some(window)=app.get_webview_window("main"){picker=picker.set_parent(&window);}
        if let Some(p)=known {let selected=if runtime{p.runtime_path}else{p.model_path};if let Some(dir)=selected.parent(){picker=picker.set_directory(dir.canonicalize().unwrap_or_else(|_|dir.to_path_buf()));}}
        let Some(file)=picker.blocking_pick_file() else{return Ok(None)};
        let path=file.into_path().map_err(|_|"Invalid local path")?;
        if runtime && path.file_name().and_then(|n|n.to_str())!=Some(if cfg!(target_os="macos") {"llama-server"} else {"llama-server.exe"}){return Err("SELECT_LLAMA_SERVER_NOT_NOUS".into())}
        if !runtime && path.extension().and_then(|n|n.to_str())!=Some("gguf"){return Err("SELECT_GGUF_MODEL".into())}
        Ok(Some(path))
    }).await.map_err(|_|"File selection unavailable".to_owned())?
}
#[tauri::command]
pub(crate) async fn confirm_local_model_profile(app:tauri::AppHandle,runtime_path:PathBuf,model_path:PathBuf)->Result<ProfileView,String>{
    tauri::async_runtime::spawn_blocking(move||{
        let profile=confirm_profile_assets(&app,runtime_path,model_path)?;
        Ok(ProfileView{profile:Some(profile),candidate:None,preview:paths(&app)?.2,snapshot:app.state::<LocalSemanticProvider>().snapshot()})
    }).await.map_err(|_|"Profile confirmation failed".to_owned())?
}
pub(crate) fn confirm_profile_assets(app:&tauri::AppHandle,runtime_path:PathBuf,model_path:PathBuf)->Result<ModelProfile,String>{
    crate::semantic_provider::verify_assets(&runtime_path,&model_path)?;
    let profile=ModelProfile{version:1,runtime_path:runtime_path.canonicalize().map_err(|_|"Missing runtime")?,model_path:model_path.canonicalize().map_err(|_|"Missing model")?,backend:backend().into(),context:4096,automatic:true};
    app.state::<LocalSemanticProvider>().configure(profile.runtime_path.clone(),profile.model_path.clone())?;
    write(&paths(app)?.0,&profile)?;
    Ok(profile)
}
#[tauri::command]
pub(crate) async fn set_local_model_automatic(app:tauri::AppHandle,enabled:bool)->Result<(),String>{
    if let Some(mut p)=load(&app)?{p.automatic=enabled;write(&paths(&app)?.0,&p)?;}
    if !enabled{app.state::<LocalSemanticProvider>().shutdown();}Ok(())
}
#[tauri::command]
pub(crate) async fn prepare_local_model(app:tauri::AppHandle)->Result<Snapshot,String>{
    if !crate::beta_loop::set_enabled(app.state::<crate::persistence::SharedSqlitePool>().inner(),None).await.map_err(|_|"Setting unavailable")? {return Err("AUTOMATIC_DISABLED".into())}
    let profile=load(&app)?.ok_or("NOT_CONFIGURED")?;
    if !profile.automatic{return Err("AUTOMATIC_DISABLED".into())}
    let provider=app.state::<LocalSemanticProvider>().inner().clone();
    tauri::async_runtime::spawn_blocking(move||provider.warm()).await.map_err(|_|"Provider preparation failed".into())
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn profile_round_trip_contains_only_device_configuration(){
  let dir=std::env::temp_dir().join(format!("nous-profile-{}",std::process::id()));fs::create_dir_all(&dir).unwrap();let path=dir.join("profile.json");
  let mut p=ModelProfile{version:1,runtime_path:"C:/models/llama-server.exe".into(),model_path:"C:/models/gemma.gguf".into(),backend:backend().into(),context:4096,automatic:true};
  write(&path,&p).unwrap();assert!(read(&path).unwrap().unwrap().automatic);p.automatic=false;write(&path,&p).unwrap();assert!(!read(&path).unwrap().unwrap().automatic);
  let text=fs::read_to_string(&path).unwrap();assert!(!text.contains("sourceId"));assert!(!text.contains("database"));fs::remove_file(path).unwrap();fs::remove_dir(dir).unwrap();
 }
 #[test]fn discovery_is_exact_and_does_not_accept_the_application(){assert!(candidate_at(Path::new("missing-workspace")).is_none());}
 #[cfg(windows)]
 #[test]fn existing_beta4_profile_shape_remains_readable(){
  let profile:ModelProfile=serde_json::from_str(r#"{"version":1,"runtimePath":"C:/runtime/llama-server.exe","modelPath":"C:/models/gemma.gguf","backend":"CUDA","context":4096,"automatic":true}"#).unwrap();
  assert_eq!(profile.backend,"CUDA");assert!(profile.automatic);assert_eq!(profile.context,4096);
 }
 #[test]fn application_binary_and_non_gguf_are_rejected_before_reading_assets(){
  assert!(crate::semantic_provider::verify_assets(Path::new("NOUS.exe"),Path::new("model.gguf")).is_err());
  assert!(crate::semantic_provider::verify_assets(Path::new("llama-server.exe"),Path::new("model.exe")).is_err());
 }
}
