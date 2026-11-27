//! Owned local worker. Device profiles live in model_profile; no transcript DB or shell access here.
use reqwest::blocking::Client;
use chrono::{Local, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

const MODEL_SHA: &str = "93567e57a8fe10b23569b9d9ec38cd005deedf71e29477c421a4b83f418a538b";
const RUNTIME_SHA: &str = "7b886298b688509ced3e92b420edd57dd3d665da72c1fc207d7a537be5870352";
const METAL_RUNTIME_SHA: &str = "41df13c126456f8e5fab2057c86a790067a85ea1dfd8fbc0071cc45fbba56262";

// The request category is supplied by the two fixed call sites. Keep the
// destination origin and transport peer, never the URL path, key or body.
fn loopback_response_evidence(response: &reqwest::blocking::Response, category: &'static str) -> Value {
    json!({
        "processId": std::process::id(),
        "destinationOrigin": response.url().origin().ascii_serialization(),
        "peerSocket": response.remote_addr().map(|peer| peer.to_string()),
        "category": category,
        "responseObservedAtMs": Utc::now().timestamp_millis(),
        "carriedCurrentSource": true,
    })
}
fn runtime_sha() -> &'static str { if cfg!(target_os = "macos") { METAL_RUNTIME_SHA } else { RUNTIME_SHA } }
fn runtime_name() -> &'static str { if cfg!(target_os = "macos") { "llama-server" } else { "llama-server.exe" } }
fn supported_local_semantic_platform() -> bool { cfg!(any(target_os = "windows", target_os = "macos")) }
const TEMPLATE_SHA: &str = "6a1015c47ccfcfa67c3b772385bccee357a4d37c3cda37bd202e9047f391ab82";
const SYSTEM: &str = include_str!("../../src/app/semantic_provider_assets/runtime_system.txt");
const SCHEMA: &str = include_str!("../../src/app/semantic_provider_assets/generation_schema.json");
fn system_prompt() -> String {
    // The same strict schema is already provided through response_format. Repeating
    // its pretty JSON in the prompt consumed the 4096-token context before inference.
    SYSTEM.trim().to_owned()
}
const IDLE: Duration = Duration::from_secs(120);
const TOTAL: Duration = Duration::from_secs(150);
pub(crate) fn verify_assets(exe: &std::path::Path, model: &std::path::Path) -> Result<(),String> {
    if exe.file_name().and_then(|n|n.to_str())!=Some(runtime_name()) || model.extension().and_then(|n|n.to_str())!=Some("gguf") {return Err("SELECT_LLAMA_SERVER_AND_GGUF".into())}
    let flag=AtomicBool::new(false);let start=Instant::now();
    for (path,expected) in [(exe,runtime_sha()),(model,MODEL_SHA)] {
        if hash_file(path,&flag,start).map_err(|(_,e)|e)?!=expected{return Err("ASSET_HASH_MISMATCH".into())}
    }
    crate::local_ai_setup::verify_managed_runtime_companions(exe)?;
    Ok(())
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
#[derive(Clone)]
struct Assets {
    exe: PathBuf,
    model: PathBuf,
}
struct ApiKeyFile(PathBuf);
impl Drop for ApiKeyFile {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}

fn create_api_key_file(directory: &Path, key: &str) -> Result<ApiKeyFile, (&'static str, String)> {
    let fail = || ("UNAVAILABLE", "Private local credential file could not be prepared".to_owned());
    fs::create_dir_all(directory.parent().ok_or_else(fail)?).map_err(|_| fail())?;
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt;
        if let Err(error) = fs::DirBuilder::new().mode(0o700).create(directory) {
            if error.kind() != std::io::ErrorKind::AlreadyExists { return Err(fail()); }
        }
    }
    #[cfg(not(unix))] fs::create_dir_all(directory).map_err(|_| fail())?;
    let metadata = fs::symlink_metadata(directory).map_err(|_| fail())?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() { return Err(fail()); }
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 { return Err(fail()); }
    }
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).map_err(|_| fail())?;
    }
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).map_err(|_| fail())?;
    let filename = format!("key-{}.txt", nonce.iter().map(|b| format!("{b:02x}")).collect::<String>());
    let path = directory.join(filename);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|_| fail())?;
    let guard = ApiKeyFile(path);
    file.write_all(key.as_bytes()).and_then(|_| file.write_all(b"\n"))
        .and_then(|_| file.flush()).map_err(|_| fail())?;
    Ok(guard)
}
struct Inner {
    assets: Option<Assets>,
    keep_ready: bool,
    child: Option<Child>,
    secret_dir: Option<PathBuf>,
    key_file: Option<ApiKeyFile>,
    base: String,
    key: String,
    status: &'static str,
    identity: Option<Value>,
    active: Option<(String, Arc<AtomicBool>)>,
    cancelled_ids: Vec<String>,
    last_activity: Instant,
    logs: Arc<Mutex<String>>,
}
impl Default for Inner {
    fn default() -> Self {
        Self {
            assets: None,
            keep_ready: false,
            child: None,
            secret_dir: None,
            key_file: None,
            base: String::new(),
            key: String::new(),
            status: "NOT_CONFIGURED",
            identity: None,
            active: None,
            cancelled_ids: Vec::new(),
            last_activity: Instant::now(),
            logs: Arc::new(Mutex::new(String::new())),
        }
    }
}
#[derive(Default, Clone)]
pub(crate) struct LocalSemanticProvider {
    inner: Arc<Mutex<Inner>>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Snapshot {
    pub(crate) status: &'static str,
    configured: bool,
    available: bool,
    identity: Option<Value>,
}
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Source {
    id: String,
    text: String,
    submitted_at_ms: i64,
}
#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub(crate) struct Context {
    revision: String,
    purpose: String,
    goal: Option<String>,
    controls: Vec<String>,
    #[serde(default, rename = "declinedUnknownIds")]
    declined_unknown_ids: Option<Vec<String>>,
    #[serde(default, rename = "withdrawnInferenceIds")]
    withdrawn_inference_ids: Option<Vec<String>>,
}
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Request {
    request_id: String,
    source: Source,
    context: Context,
    #[serde(skip)]
    clarification_context: Option<Value>,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Response {
    status: &'static str,
    raw_output: Option<String>,
    raw_http_response: Option<String>,
    semantic_safety: Option<Value>,
    provider_input: Option<Value>,
    request_submitted: bool,
    identity: Option<Value>,
    diagnostic: Option<String>,
}
impl Response {
    fn failure(status: &'static str, reason: &str) -> Self {
        Self {
            status,
            raw_output: None,
            raw_http_response: None,
            semantic_safety: None,
            provider_input: None,
            request_submitted: false,
            identity: None,
            diagnostic: Some(reason.to_owned()),
        }
    }

    #[cfg(feature = "desktop-smoke")]
    fn smoke_clarification(source:&Source)->Self{
        let excerpt="我没去参加那场活动";
        let output=json!({"sourceTurnId":source.id,"recommendedInteractionAction":"CLARIFY","items":[{"id":"item0","kind":"event","perspective":"user","modality":"reported","meaning":excerpt,"support":{"sourceTurnId":source.id,"excerpt":excerpt}}],"unknowns":[{"kind":"UNCERTAIN_REFERENCE","description":"那场活动具体指哪一次","canSafelyRemain":false}],"sufficientForCurrentPurpose":false,"clarification":{"targetUnknownIndex":0,"materialImpact":{"description":"活动指代影响当前经历的理解","changesCurrentUnderstanding":true},"proposedQuestion":"你说的‘那场活动’是哪一场？","questionBasis":{"itemIds":["item0"],"description":"用户想厘清没去参加的活动"},"introducedAssumptions":[],"unknownCanRemain":false,"userMayDecline":true}}).to_string();
        Self{status:"READY",raw_output:Some(output),raw_http_response:None,semantic_safety:None,provider_input:None,request_submitted:false,identity:Some(json!({"provider":"TASK030_ENGINEERING_CLARIFICATION_FIXTURE_NOT_GEMMA"})),diagnostic:Some("ENGINEERING_FIXTURE_NOT_GEMMA".into())}
    }
}
fn stop(inner: &mut Inner, status: &'static str) {
    if let Some((_, flag)) = &inner.active {
        flag.store(true, Ordering::SeqCst);
    }
    if let Some(mut child) = inner.child.take() {
        let _ = child.kill();
        let _ = child.wait();
    }
    inner.key_file.take(); // Remove only after the owned server has exited.
    inner.base.clear();
    inner.key.clear();
    inner.logs = Arc::new(Mutex::new(String::new()));
    inner.status = status;
}
impl LocalSemanticProvider {
    pub(crate) fn set_secret_dir(&self, path: PathBuf) {
        self.inner.lock().unwrap().secret_dir = Some(path);
    }
    #[cfg(feature = "desktop-smoke")]
    pub(crate) fn smoke_diagnostics(&self) -> Value {
        let s=self.inner.lock().unwrap();
        let logs=s.logs.lock().unwrap().clone();
        json!({"status":s.status,"identity":s.identity,"ownedPid":s.child.as_ref().map(|c|c.id()),"logs":logs})
    }
    pub(crate) fn shutdown(&self) {
        if let Ok(mut inner) = self.inner.lock() {
            stop(&mut inner, "UNAVAILABLE");
        }
    }
    pub(crate) fn snapshot(&self) -> Snapshot {
        let mut s = self.inner.lock().unwrap();
        if s.child
            .as_mut()
            .is_some_and(|c| c.try_wait().ok().flatten().is_some())
        {
            stop(&mut s, "FAILED");
        }
        Snapshot {
            status: s.status,
            configured: s.assets.is_some(),
            available: supported_local_semantic_platform(),
            identity: s.identity.clone(),
        }
    }
    pub(crate) fn configure(&self, exe: PathBuf, model: PathBuf) -> Result<Snapshot, String> {
        if !supported_local_semantic_platform() {
            return Err("LOCAL_SEMANTIC_PROVIDER_PLATFORM_UNSUPPORTED".into());
        }
        if !exe.is_file()
            || !model.is_file()
            || exe.file_name().and_then(|n| n.to_str()) != Some(runtime_name())
            || model.extension().and_then(|n| n.to_str()) != Some("gguf")
        {
            return Err("Invalid explicit local assets".into());
        }
        let mut s = self.inner.lock().unwrap();
        if s.active.is_some() {
            return Err("BUSY".into());
        }
        stop(&mut s, "UNAVAILABLE");
        s.assets = Some(Assets {
            exe: exe.canonicalize().map_err(|_| "Missing runtime")?,
            model: model.canonicalize().map_err(|_| "Missing model")?,
        });
        s.identity = None;
        drop(s);
        Ok(self.snapshot())
    }
    fn cancel(&self, id: &str) {
        let mut s = self.inner.lock().unwrap();
        if s.active.as_ref().is_some_and(|(active, _)| active == id) {
            stop(&mut s, "CANCELLED");
        } else {
            if s.cancelled_ids.len() >= 128 {
                s.cancelled_ids.remove(0);
            }
            s.cancelled_ids.push(id.to_owned());
        }
    }
    fn run(&self, request: Request) -> Response {
        if !valid_request(&request) {
            return Response::failure("INVALID_RESULT", "Invalid current-turn request");
        }
        let flag = Arc::new(AtomicBool::new(false));
        let start = Instant::now();
        {
            let mut s = self.inner.lock().unwrap();
            if let Some(i) = s
                .cancelled_ids
                .iter()
                .position(|id| id == &request.request_id)
            {
                s.cancelled_ids.remove(i);
                return Response::failure("CANCELLED", "Cancelled before worker dispatch");
            }
            if s.assets.is_none() {
                return Response::failure("NOT_CONFIGURED", "No provider configured");
            }
            if s.active.is_some() {
                return Response::failure("BUSY", "Only one owned semantic request may run");
            }
            s.active = Some((request.request_id.clone(), flag.clone()));
        }
        let dispatched = AtomicBool::new(false);
        let mut observed_responses = Vec::with_capacity(2);
        let mut response = match self.perform(&request, &flag, &dispatched, start, &mut observed_responses) {
            Ok(r) => r,
            Err((status, reason)) => Response::failure(status, &reason),
        };
        let mut s = self.inner.lock().unwrap();
        if flag.load(Ordering::SeqCst) {
            response = Response::failure("CANCELLED", "Request cancelled; no result published");
        }
        let mut actual_identity = s.identity.clone();
        if let Some(identity) = actual_identity.as_mut().and_then(Value::as_object_mut) {
            if !observed_responses.is_empty() {
                identity.insert("observedLoopbackResponses".into(), json!(observed_responses));
            }
        }
        if response.status != "READY" {
            stop(&mut s, response.status);
        } else {
            s.status = "READY";
            s.last_activity = Instant::now();
        }
        if response.provider_input.is_none(){response.provider_input = Some(payload(&request));}
        response.request_submitted = dispatched.load(Ordering::SeqCst);
        response.identity = actual_identity;
        s.active = None;
        response
    }
    fn ensure_loaded(&self, flag: &AtomicBool, start: Instant) -> Result<(), (&'static str,String)> {
        let fail = |s,r:&str| (s,r.to_owned());
        check(flag, start)?;
        let client = Client::builder()
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(2))
            .build()
            .map_err(|_| fail("FAILED", "Local transport construction failed"))?;
        let needs_load = {
            let mut s = self.inner.lock().unwrap();
            if s.child
                .as_mut()
                .is_some_and(|c| c.try_wait().ok().flatten().is_some())
            {
                stop(&mut s, "FAILED");
            }
            s.child.is_none()
        };
        if needs_load {
            let assets = {
                let mut s = self.inner.lock().unwrap();
                s.status = "STARTING";
                s.assets.clone().unwrap()
            };
            for (p, expected) in [(&assets.exe, runtime_sha()), (&assets.model, MODEL_SHA)] {
                if hash_file(p, flag, start)? != expected {
                    return Err(fail("UNAVAILABLE","Selected model/runtime hash does not match this experimental configuration"));
                }
            }
            let port = TcpListener::bind("127.0.0.1:0")
                .map_err(|_| fail("FAILED", "Loopback port unavailable"))?
                .local_addr()
                .unwrap()
                .port();
            let mut key_bytes = [0u8; 32];
            getrandom::fill(&mut key_bytes)
                .map_err(|_| fail("UNAVAILABLE", "Local credential generation failed"))?;
            let key = key_bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let secret_dir = self.inner.lock().unwrap().secret_dir.clone()
                .ok_or_else(|| fail("UNAVAILABLE", "Local credential directory unavailable"))?;
            let key_file = create_api_key_file(&secret_dir, &key)?;
            let base = format!("http://127.0.0.1:{port}");
            let logs = Arc::new(Mutex::new(String::new()));
            let mut command = Command::new(&assets.exe);
            command
                .current_dir(assets.exe.parent().unwrap())
                .args(server_args(&assets.model, port, &key_file.0))
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            for (k, _) in std::env::vars_os() {
                if k.to_string_lossy()
                    .to_ascii_uppercase()
                    .starts_with("LLAMA_")
                {
                    command.env_remove(k);
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                command.creation_flags(0x08000000);
            }
            let mut s = self.inner.lock().unwrap();
            check(flag, start)?;
            let mut child = command
                .spawn()
                .map_err(|_| fail("UNAVAILABLE", "Owned runtime could not start"))?;
            for pipe in [
                child
                    .stdout
                    .take()
                    .map(|p| Box::new(p) as Box<dyn Read + Send>),
                child
                    .stderr
                    .take()
                    .map(|p| Box::new(p) as Box<dyn Read + Send>),
            ]
            .into_iter()
            .flatten()
            {
                let logs = logs.clone();
                thread::spawn(move || {
                    let mut stream = pipe;
                    let mut buffer = [0u8; 4096];
                    while let Ok(n) = stream.read(&mut buffer) {
                        if n == 0 {
                            break;
                        }
                        let mut text = logs.lock().unwrap();
                        let remaining = 65536usize.saturating_sub(text.len());
                        let piece = String::from_utf8_lossy(&buffer[..n]);
                        for c in piece.chars() {
                            if text.len() + c.len_utf8() > 65536 || remaining == 0 {
                                break;
                            }
                            text.push(c);
                        }
                    }
                });
            }
            s.child = Some(child);
            s.key_file = Some(key_file);
            s.base = base.clone();
            s.key = key.clone();
            s.logs = logs.clone();
            drop(s);
            let load_start = Instant::now();
            loop {
                check(flag, start)?;
                if load_start.elapsed() > Duration::from_secs(90) {
                    return Err(fail("TIMED_OUT", "Model readiness timeout"));
                }
                {
                    let mut s = self.inner.lock().unwrap();
                    if s.child
                        .as_mut()
                        .is_none_or(|c| c.try_wait().ok().flatten().is_some())
                    {
                        return Err(fail("FAILED", "Runtime exited during load"));
                    }
                }
                if client
                    .get(format!("{base}/health"))
                    .bearer_auth(&key)
                    .send()
                    .is_ok_and(|r| r.status().is_success())
                {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
            let log = logs.lock().unwrap().clone();
            let placement = placement_evidence(&log)
                .ok_or_else(|| fail("UNAVAILABLE", "Actual GPU placement not established"))?;
            let props: Value = client
                .get(format!("{base}/props"))
                .bearer_auth(&key)
                .send()
                .and_then(|r| r.error_for_status())
                .and_then(|r| r.json())
                .map_err(|_| fail("FAILED", "Template evidence unavailable"))?;
            if props["chat_template"]
                .as_str()
                .map(|s| digest(s.as_bytes()))
                .as_deref()
                != Some(TEMPLATE_SHA)
            {
                return Err(fail("UNAVAILABLE", "Runtime chat template mismatch"));
            }
            let mut s = self.inner.lock().unwrap();
            s.identity = Some(
                json!({"provider":"Gemma 4 12B IT QAT Q4_0","qualification":"EXPERIMENTAL_NOT_FORMALLY_QUALIFIED","modelSha256":MODEL_SHA,"runtimeSha256":runtime_sha(),"llamaCppBuild":"11146 / 7fe450e19","chatTemplateSha256":TEMPLATE_SHA,"context":4096,"actualPlacement":placement.clone(),"actualCudaPlacement":if cfg!(windows){Some(placement)}else{None},"schemaSha256":digest(SCHEMA.as_bytes()),"promptSha256":digest(system_prompt().as_bytes()),"ownedPid":s.child.as_ref().map(Child::id)}),
            );
            let weak = Arc::downgrade(&self.inner);
            thread::spawn(move || loop {
                thread::sleep(Duration::from_secs(5));
                let Some(inner) = weak.upgrade() else {
                    break;
                };
                let mut s = inner.lock().unwrap();
                if s.child.is_none() {
                    break;
                }
                if !s.keep_ready && s.active.is_none() && s.last_activity.elapsed() >= IDLE {
                    stop(&mut s, "UNAVAILABLE");
                    break;
                }
            });
        }
        Ok(())
    }
    pub(crate) fn warm(&self) -> Snapshot {
        let flag = Arc::new(AtomicBool::new(false));
        { let mut s=self.inner.lock().unwrap();
          if s.assets.is_none() || s.active.is_some() { drop(s); return self.snapshot(); }
          s.keep_ready=true; s.active=Some(("__startup__".into(),flag.clone())); s.status="STARTING";
        }
        let result=self.ensure_loaded(&flag,Instant::now());
        { let mut s=self.inner.lock().unwrap();
          match result { Ok(()) if !flag.load(Ordering::SeqCst)=>{s.status="READY";s.last_activity=Instant::now();},Err((status,_))=>stop(&mut s,status),_=>stop(&mut s,"CANCELLED") }
          s.active=None;
        }
        self.snapshot()
    }
    fn perform(
        &self,
        request: &Request,
        flag: &AtomicBool,
        dispatched: &AtomicBool,
        start: Instant,
        observed_responses: &mut Vec<Value>,
    ) -> Result<Response, (&'static str, String)> {
        let fail = |s, r: &str| (s, r.to_owned());
        self.ensure_loaded(flag, start)?;
        let client = Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(2)).build().map_err(|_| ("FAILED", "Local transport construction failed".to_owned()))?;
        check(flag, start)?;
        let (base, key) = {
            let mut s = self.inner.lock().unwrap();
            s.status = "BUSY";
            (s.base.clone(), s.key.clone())
        };
        let mut payload = payload(request);
        let token_response = client
            .post(format!("{base}/v1/chat/completions/input_tokens"))
            .bearer_auth(&key)
            .json(&payload)
            .send()
            .map_err(|_| fail("UNAVAILABLE", "Exact input token evidence unavailable"))?;
        observed_responses.push(loopback_response_evidence(&token_response, "input_token_count"));
        let tokens: Value = token_response.error_for_status()
            .and_then(|r| r.json())
            .map_err(|_| fail("UNAVAILABLE", "Exact input token evidence unavailable"))?;
        let Some(first_output_budget)=tokens["input_tokens"].as_u64().and_then(output_budget) else {
            return Err(fail(
                "UNAVAILABLE",
                "Exact current turn exceeds context budget; no truncation or generation",
            ));
        };
        payload["max_tokens"]=json!(first_output_budget);
        check(flag, start)?;
        let budget = TOTAL.saturating_sub(start.elapsed());
        dispatched.store(true, Ordering::SeqCst);
        let response = client
            .post(format!("{base}/v1/chat/completions"))
            .bearer_auth(&key)
            .timeout(budget)
            .json(&payload)
            .send()
            .map_err(|e| {
                fail(
                    if e.is_timeout() {
                        "TIMED_OUT"
                    } else {
                        "FAILED"
                    },
                    "Local inference transport failed",
                )
            })?;
        observed_responses.push(loopback_response_evidence(&response, "semantic_completion"));
        let success = response.status().is_success();
        let mut body = String::new();
        response
            .take(262145)
            .read_to_string(&mut body)
            .map_err(|_| fail("FAILED", "Local response unavailable"))?;
        check(flag, start)?;
        if body.len() > 262144 {
            return Err(fail("INVALID_RESULT", "Response too large"));
        }
        let parsed = serde_json::from_str::<Value>(&body).ok();
        let output = parsed
            .as_ref()
            .and_then(|v| v["choices"][0]["message"]["content"].as_str())
            .map(str::to_owned);
        let complete = parsed
            .as_ref()
            .and_then(|v| v["choices"][0]["finish_reason"].as_str())
            == Some("stop");
        let mut result=Response {
            status: if success && complete && output.is_some() {
                "READY"
            } else {
                "INVALID_RESULT"
            },
            raw_output: output,
            raw_http_response: Some(body),
            semantic_safety: None,
            provider_input: Some(payload),
            request_submitted: true,
            identity: None,
            diagnostic: if success && complete {
                None
            } else {
                Some("Non-success or incomplete model response; no publication".into())
            },
        };
        if result.status=="READY" {
            let wire:Value=serde_json::from_str(result.raw_output.as_deref().unwrap_or("")).unwrap_or(Value::Null);
            if crate::historical_retrieval::validate_wire(&wire,&request.source.id,&request.source.text).is_err(){
                result.status="INVALID_RESULT";result.diagnostic=Some("SAFETY_INVALID_SOURCE_WIRE".into());return Ok(result);
            }
            if crate::semantic_safety::stance_conflict(&request.source.text, &wire) {
                result.status = "INVALID_RESULT";
                result.diagnostic = Some("SAFETY_SOURCE_STANCE_CONFLICT".into());
                return Ok(result);
            }
            if let Err(reason)=crate::semantic_safety::source_constraints(&wire){result.status="INVALID_RESULT";result.diagnostic=Some(reason);return Ok(result);}
            result.semantic_safety=Some(json!({"policy":"CURRENT_SOURCE_RESTRICTIONS_V1","authority":"UNCONFIRMED_NOT_EVIDENCE","automaticGeneralDecisionQualified":false,"explicitUserReviewRequired":true}));

        }
        Ok(result)
    }
}
fn check(flag: &AtomicBool, start: Instant) -> Result<(), (&'static str, String)> {
    if flag.load(Ordering::SeqCst) {
        Err(("CANCELLED", "Cancellation requested".into()))
    } else if start.elapsed() >= TOTAL {
        Err(("TIMED_OUT", "Total semantic budget expired".into()))
    } else {
        Ok(())
    }
}
fn hash_file(
    path: &std::path::Path,
    flag: &AtomicBool,
    start: Instant,
) -> Result<String, (&'static str, String)> {
    let mut file =
        File::open(path).map_err(|_| ("UNAVAILABLE", "Selected asset missing".into()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];
    loop {
        check(flag, start)?;
        let n = file
            .read(&mut buffer)
            .map_err(|_| ("UNAVAILABLE", "Selected asset unreadable".into()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}
fn valid_request(r: &Request) -> bool {
    !r.request_id.is_empty()
        && !r.source.id.is_empty()
        && !r.source.text.trim().is_empty()
        && r.source.text.len() <= 16384
        && r.source.submitted_at_ms >= 0
        && !r.context.revision.is_empty()
        && ["record", "understand"].contains(&r.context.purpose.as_str())
        && r.context.goal.as_ref().is_none_or(|g| g.len() <= 2048)
        && r.context.controls.iter().all(|c| {
            [
                "ALLOW_CLARIFICATION",
                "NO_MORE_QUESTIONS",
                "RECORD_ONLY",
                "NO_ANALYSIS",
                "STOP_RESPONSE",
            ]
            .contains(&c.as_str())
        })
        && r.context
            .declined_unknown_ids
            .as_ref()
            .is_none_or(|v| v.len() <= 100)
        && r.context
            .withdrawn_inference_ids
            .as_ref()
            .is_none_or(|v| v.len() <= 100)
}
fn payload(r: &Request) -> Value {
    let mut context = json!({"purpose":r.context.purpose});
    // A language hint, never a cognitive classifier. Weight Han characters by
    // words rather than comparing them one-for-one with Latin letters.
    let han=r.source.text.chars().filter(|c|('\u{4e00}'..='\u{9fff}').contains(c)).count();
    let latin=r.source.text.chars().filter(|c|c.is_ascii_alphabetic()).count();
    context["sourceLanguage"]=json!(if han>0&&han*4>=latin {"Simplified Chinese (zh-CN)"}else{"English (en)"});
    if let Some(goal) = &r.context.goal {
        context["goal"] = json!(goal);
    }
    // Relative expressions refer to the saved source, not the inference/retry day.
    // The original capture zone was not stored. Current device local time is a
    // reading aid only; zone-dependent calendar boundaries must remain unknown.
    context["sourceSubmittedAtMs"] = json!(r.source.submitted_at_ms);
    context["sourceSubmittedAtUtc"] = json!(Utc.timestamp_millis_opt(r.source.submitted_at_ms).single().map(|t| t.to_rfc3339()));
    context["sourceSubmittedAtDeviceLocal"] = json!(Local.timestamp_millis_opt(r.source.submitted_at_ms).single().map(|t| t.to_rfc3339()));
    context["deviceLocalTimeCaveat"] = json!("Original capture timezone was not stored; this is the device timezone at analysis. Do not infer a calendar-day relation from it when the zone matters.");
    if let Some(link)=&r.clarification_context {context["clarificationContext"]=json!({"parentSourceId":link["parentSourceId"],"role":"LINK_ONLY_NOT_CURRENT_EVIDENCE","constraint":"Extract only the new answer. The parent text is intentionally unavailable. Unresolved references may remain unknown; do not invent them or treat an answer as authorization."});}
    let mut schema:Value=serde_json::from_str(SCHEMA).unwrap();
    for branch in schema["$defs"]["items"]["items"]["oneOf"].as_array_mut().unwrap(){
        let required=branch["required"].as_array_mut().unwrap();
        for name in ["temporalScope","endorsement"]{if !required.contains(&json!(name)){required.push(json!(name));}}
        branch["properties"]["support"]["properties"]["sourceTurnId"]=json!({"const":r.source.id});
        branch["properties"]["support"]["properties"]["excerpt"]=json!({"enum":source_excerpts(&r.source.text)});
    }
    schema["$defs"]["reportedRelations"]["items"]["properties"]["support"]["properties"]["sourceTurnId"]=json!({"const":r.source.id});
    schema["$defs"]["reportedRelations"]["items"]["properties"]["support"]["properties"]["excerpt"]=json!({"enum":source_excerpts(&r.source.text)});
    if r.context.controls.iter().any(|c|c=="NO_MORE_QUESTIONS") {
        // Apply trusted user controls before generation as well as after it. A model
        // must not be offered a clarification branch the user has already forbidden.
        schema["oneOf"].as_array_mut().unwrap().retain(|branch|branch["properties"]["recommendedInteractionAction"]["const"]!="CLARIFY");
    }
    json!({"seed":42,"temperature":0.2,"top_p":0.8,"top_k":20,"max_tokens":1536,"stream":false,"cache_prompt":false,"chat_template_kwargs":{"enable_thinking":false},"messages":[{"role":"system","content":system_prompt()},{"role":"user","content":json!({"sourceTurnId":r.source.id,"user_message":r.source.text,"model_visible_context":context,"interaction_restrictions":r.context.controls}).to_string()}],"response_format":{"type":"json_schema","json_schema":{"name":"nous_limited_semantic_provider_wire_v3","schema":schema}}})
}
fn output_budget(input:u64)->Option<u64>{
    // Exact full input, no truncation. Keep template headroom and enough room for
    // a finite extraction; an incomplete/invalid result still fails closed.
    let remaining=4096u64.checked_sub(input)?.checked_sub(32)?;
    (remaining>=512).then_some(remaining.min(1536))
}
fn source_excerpts(text:&str)->Vec<String>{
    // Mechanical source spans only; no semantic claims. Include complete sentences,
    // adjacent pairs and the intact message so context/negation need not be dropped.
    let parts:Vec<&str>=text.split_inclusive(['。','！','？','\n']).map(str::trim).filter(|s|!s.is_empty()).take(80).collect();
    let mut spans=vec![text.to_owned()];
    for (i,part) in parts.iter().enumerate(){
        spans.push((*part).to_owned());
        if let Some(next)=parts.get(i+1){
            let start=text.find(part).unwrap();let after=start+part.len();
            if let Some(offset)=text[after..].find(next){spans.push(text[start..after+offset+next.len()].to_owned());}
        }
    }
    spans.sort();spans.dedup();spans
}
fn server_args(model: &std::path::Path, port: u16, key_file: &Path) -> Vec<String> {
    let fixed = [
        "--offline",
        "--no-webui",
        "--no-agent",
        "--no-mmproj",
        "--jinja",
        "--ctx-size",
        "4096",
        "--parallel",
        "1",
        "--n-gpu-layers",
        "99",
        "--main-gpu",
        "0",
        "--split-mode",
        "none",
        "--fit",
        "off",
        "--threads",
        "8",
        "--batch-size",
        "512",
        "--ubatch-size",
        "512",
        "--cache-ram",
        "0",
        "--no-cache-prompt",
        "--reasoning",
        "off",
        "--reasoning-budget",
        "0",
        "--log-verbosity",
        "4",
        "--log-colors",
        "off",
    ];
    let mut args = vec![
        "--model".into(),
        model.to_string_lossy().into_owned(),
        "--host".into(),
        "127.0.0.1".into(),
        "--port".into(),
        port.to_string(),
        "--api-key-file".into(),
        key_file.to_string_lossy().into_owned(),
    ];
    args.extend(fixed.map(str::to_owned));
    args
}
fn cuda_evidence(log: &str) -> Option<Value> {
    if log.to_lowercase().contains("out of memory")
        || log.contains("CUDA error")
        || log.contains("CUDA fatal")
        || !log.contains("using device CUDA0")
        || !log.contains("offloaded 49/49 layers to GPU")
        || !log.lines().any(|l| {
            l.contains("n_ctx") && l.split('=').next_back().is_some_and(|v| v.trim() == "4096")
        })
    {
        return None;
    }
    Some(
        json!({"offloaded":49,"total":49,"backend":"CUDA0","evidence":log.lines().filter(|l|l.contains("using device CUDA0")||l.contains("offloaded ")||l.contains("n_layer")||l.contains("n_ctx")).collect::<Vec<_>>() }),
    )
}
fn placement_evidence(log: &str) -> Option<Value> {
    #[cfg(windows)] { cuda_evidence(log) }
    #[cfg(target_os = "macos")] {
        let lower = log.to_ascii_lowercase();
        if !lower.contains("metal") || lower.contains("out of memory") || !log.contains("offloaded 49/49 layers to GPU")
            || !log.lines().any(|l| l.contains("n_ctx") && l.split('=').next_back().is_some_and(|v| v.trim() == "4096")) { return None; }
        Some(json!({"offloaded":49,"total":49,"backend":"Metal","evidence":log.lines().filter(|l|l.contains("Metal")||l.contains("offloaded ")||l.contains("n_ctx")).collect::<Vec<_>>()}))
    }
    #[cfg(not(any(windows,target_os = "macos")))] { let _ = log; None }
}

#[tauri::command]
pub(crate) fn semantic_provider_status(state: State<'_, LocalSemanticProvider>) -> Snapshot {
    state.snapshot()
}
#[tauri::command]
pub(crate) fn unload_semantic_provider(state: State<'_, LocalSemanticProvider>) -> Snapshot {
    state.shutdown();
    state.snapshot()
}
#[tauri::command]
pub(crate) fn cancel_semantic_proposal(
    request_id: String,
    state: State<'_, LocalSemanticProvider>,
) {
    state.cancel(&request_id);
}
#[tauri::command]
pub(crate) async fn select_semantic_provider_assets(
    app: tauri::AppHandle,
) -> Result<Snapshot, String> {
    if !supported_local_semantic_platform() {
        return Err("LOCAL_SEMANTIC_PROVIDER_PLATFORM_UNSUPPORTED".into());
    }
    #[cfg(feature = "desktop-smoke")]
    if let Some(bound)=app.try_state::<crate::desktop_smoke::BoundSmoke>() {
        let (exe,model)=bound.selected_assets()?;
        return app.state::<LocalSemanticProvider>().configure(exe,model);
    }
    tauri::async_runtime::spawn_blocking(move || {
        let runtime_picker = app.dialog().file().set_title(if cfg!(target_os = "macos") {
            "Select local llama-server · experimental"
        } else {
            "Select local llama-server.exe · experimental"
        });
        #[cfg(windows)] let runtime_picker = runtime_picker.add_filter("llama.cpp runtime", &["exe"]);
        let exe = runtime_picker.blocking_pick_file()
            .ok_or("CANCELLED")?
            .into_path()
            .map_err(|_| "Invalid runtime path")?;
        let model = app
            .dialog()
            .file()
            .set_title("Select Gemma GGUF · experimental")
            .add_filter("GGUF model", &["gguf"])
            .blocking_pick_file()
            .ok_or("CANCELLED")?
            .into_path()
            .map_err(|_| "Invalid model path")?;
        app.state::<LocalSemanticProvider>().configure(exe, model)
    })
    .await
    .map_err(|_| "File selection failed".to_owned())?
}
#[tauri::command]
pub(crate) async fn request_semantic_proposal(mut request: Request, app: tauri::AppHandle) -> Response {
    if !supported_local_semantic_platform() {
        return Response::failure("UNAVAILABLE", "LOCAL_SEMANTIC_PROVIDER_PLATFORM_UNSUPPORTED");
    }
    // Native source ownership is authoritative; never infer from fabricated UI prose.
    let database = app.state::<crate::persistence::SharedSqlitePool>();
    let repository = crate::persistence::SqliteSelfModelRepository::new(database.inner().clone());
    let Ok(turns) = crate::application::load_raw_user_turns(&repository).await else {
        return Response::failure("UNAVAILABLE", "Stored source unavailable");
    };
    let matching: Vec<_> = turns
        .iter()
        .filter(|t| t.id().as_str() == request.source.id)
        .collect();
    if matching.len() != 1
        || matching[0].text() != request.source.text
        || matching[0].submitted_at_ms() != request.source.submitted_at_ms
    {
        return Response::failure("UNAVAILABLE", "Stored source mismatch/deleted");
    }
    match crate::beta_loop::answer_context(database.inner(), &request.source.id).await {
        Ok(context)=>request.clarification_context=context,
        Err(_)=>return Response::failure("UNAVAILABLE","Clarification provenance unavailable"),
    }
    if request.clarification_context.is_some() {request.context.controls=vec!["NO_MORE_QUESTIONS".into()];}
    let binding=match crate::semantic_evidence::capture(database.inner(),&request.source.id,&request.source.text,request.source.submitted_at_ms).await {
        Ok(v)=>v,Err(_)=>return Response::failure("UNAVAILABLE","CURRENT_SOURCE_REVIEW_REQUIRED"),
    };
    #[cfg(feature="isolated-qa")]
    if let Some(session)=app.try_state::<crate::qa_isolation::SessionDirectory>() {
        // Explicit isolated injection file. No normal/production build has this path.
        let path=session.0.join("controlled-fixtures.json");
        if path.is_file() {
            let data=match fs::read(&path){Ok(v) if v.len()<131072=>v,_=>return Response::failure("UNAVAILABLE","QA fixture unreadable")};
            let fixtures:Value=match serde_json::from_slice(&data){Ok(v)=>v,Err(_)=>return Response::failure("INVALID_RESULT","QA fixture invalid")};
            if let Some(wire)=fixtures.get(&request.source.text) {
                return Response{status:"READY",raw_output:Some(wire.to_string().replace("__SOURCE_ID__",&request.source.id)),raw_http_response:None,semantic_safety:None,provider_input:None,request_submitted:false,identity:Some(json!({"provider":"TASK050_CONTROLLED_GUI_NOT_GEMMA","sourceBinding":binding})),diagnostic:Some("CONTROLLED_ISOLATED_INJECTION".into())};
            }
            return Response::failure("UNAVAILABLE","QA controlled scenario missing; no model fallback");
        }
    }
    #[cfg(feature = "desktop-smoke")]
    if app.try_state::<crate::desktop_smoke::BoundSmoke>().is_some()
        && request.source.text == "我没去参加那场活动。我想弄清这件事，但还没说是哪场活动。"
    { return Response::smoke_clarification(&request.source); }
    let source=request.source.clone();
    let state = app.state::<LocalSemanticProvider>().inner().clone();
    let mut response=tauri::async_runtime::spawn_blocking(move || state.run(request))
        .await.unwrap_or_else(|_| Response::failure("FAILED", "Worker task failed"));
    if response.status=="READY" {
        if crate::semantic_evidence::capture(database.inner(),&source.id,&source.text,source.submitted_at_ms).await.ok().as_ref()!=Some(&binding) {
            response.status="INVALID_RESULT";response.diagnostic=Some("SOURCE_CHANGED_DURING_ANALYSIS".into());
        } else {
            let identity=response.identity.get_or_insert_with(||json!({}));
            identity["sourceBinding"]=binding;
            identity["extractionScope"]=json!("CURRENT_SOURCE_ONLY_NOT_ENTAILMENT_PROOF");
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_context_budget_preserves_input_and_bounds_output(){
        assert_eq!(output_budget(2000),Some(1536));
        assert_eq!(output_budget(3000),Some(1064));
        assert_eq!(output_budget(3552),Some(512));
        assert_eq!(output_budget(3553),None);
        assert_eq!(output_budget(5000),None);
        assert!(!system_prompt().contains("\"$defs\""));
        assert!(system_prompt().contains("NO_MORE_QUESTIONS"));
    }
    #[test]
    fn no_more_questions_removes_generation_branch_without_repairing_output(){
        let mut r:Request=serde_json::from_value(json!({"requestId":"r","source":{"id":"s","text":"synthetic source","submittedAtMs":1},"context":{"revision":"r","purpose":"record","controls":["NO_MORE_QUESTIONS"]}})).unwrap();
        let p=payload(&r);let branches=p["response_format"]["json_schema"]["schema"]["oneOf"].as_array().unwrap();
        assert_eq!(branches.len(),2);assert!(!branches.iter().any(|b|b["properties"]["recommendedInteractionAction"]["const"]=="CLARIFY"));
        assert!(branches.iter().any(|b|b["properties"]["recommendedInteractionAction"]["const"]=="STOP_OR_LIMIT"));
        r.context.controls=vec!["ALLOW_CLARIFICATION".into()];assert_eq!(payload(&r)["response_format"]["json_schema"]["schema"]["oneOf"].as_array().unwrap().len(),3);
    }
    #[test]
    fn temporal_reference_uses_saved_time_not_retry_time(){
        let r:Request=serde_json::from_value(json!({"requestId":"r","source":{"id":"s","text":"以前我相信旧观点。现在我相信新观点。","submittedAtMs":1790899200000_i64},"context":{"revision":"r","purpose":"record","controls":["NO_MORE_QUESTIONS"]}})).unwrap();
        let p=payload(&r);
        let visible:Value=serde_json::from_str(p["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(visible["model_visible_context"]["sourceSubmittedAtMs"],1790899200000_i64);
        assert!(visible["model_visible_context"]["sourceSubmittedAtUtc"].as_str().unwrap().starts_with("2026-10"));
        assert!(visible["model_visible_context"]["sourceSubmittedAtDeviceLocal"].as_str().unwrap().contains("2026"));
        assert_eq!(visible["user_message"],r.source.text);
    }
    #[test]
    fn generation_source_choices_are_exact_and_keep_negation_context(){
        let source="以前我认为努力能保证结果，后来我相信只能降低风险。\n这不代表已经不焦虑。";
        let spans=source_excerpts(source);assert!(spans.iter().all(|s|source.contains(s)));assert!(spans.contains(&source.to_owned()));
        assert!(spans.iter().any(|s|s=="这不代表已经不焦虑。"));assert!(!spans.iter().any(|s|s=="已经不焦虑"));
    }
    #[test]
    fn availability_reports_supported_platform_path_without_claiming_readiness() {
        let snapshot = LocalSemanticProvider::default().snapshot();
        assert_eq!(snapshot.available, cfg!(any(target_os = "windows", target_os = "macos")));
        assert!(!snapshot.configured);
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_metal_placement_requires_actual_runtime_evidence() {
        assert_eq!(runtime_name(), "llama-server");
        assert!(supported_local_semantic_platform());
        assert!(placement_evidence("Metal device\noffloaded 49/49 layers to GPU\nn_ctx = 4096").is_some());
        assert!(placement_evidence("Metal device\noffloaded 0/49 layers to GPU\nn_ctx = 4096").is_none());
        assert!(placement_evidence("Metal device\noffloaded 49/49 layers to GPU\nn_ctx = 2048").is_none());
    }
    #[cfg(target_os = "macos")]
    #[test]
    fn macos_semantic_worker_reaches_authenticated_loopback_client() {
        use std::io::{BufRead, BufReader};
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = thread::spawn(move || {
            for path in ["/v1/chat/completions/input_tokens", "/v1/chat/completions"] {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((stream, _)) => break stream,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                        Err(error) => panic!("synthetic local server did not receive request: {error}"),
                    }
                };
                stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut request_line = String::new();
                reader.read_line(&mut request_line).unwrap();
                assert!(request_line.starts_with(&format!("POST {path} HTTP/")), "{request_line}");
                let mut authorized = false;
                let mut body_length = 0usize;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" { break; }
                    let lower = line.to_ascii_lowercase();
                    authorized |= lower.trim() == "authorization: bearer synthetic-test-key";
                    if let Some(length) = lower.strip_prefix("content-length:") { body_length = length.trim().parse().unwrap(); }
                }
                assert!(authorized);
                let mut body = vec![0u8; body_length];
                reader.read_exact(&mut body).unwrap();
                let input: Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(input["messages"][1]["role"], "user");
                let response = if path.ends_with("input_tokens") {
                    json!({"input_tokens":128}).to_string()
                } else {
                    assert!(input["max_tokens"].as_u64().is_some());
                    json!({"choices":[{"message":{"content":"{\"sourceTurnId\":\"synthetic-source\",\"recommendedInteractionAction\":\"NO_QUESTION\"}"},"finish_reason":"stop"}]}).to_string()
                };
                write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}", response.len()).unwrap();
                stream.flush().unwrap();
            }
        });
        let p = LocalSemanticProvider::default();
        {
            // Synthetic local HTTP only: production loading still checks pinned files, template and GPU placement.
            let mut state = p.inner.lock().unwrap();
            state.assets = Some(Assets { exe: PathBuf::from("synthetic-runtime"), model: PathBuf::from("synthetic-model") });
            state.child = Some(Command::new("/bin/sleep").arg("15").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap());
            state.base = format!("http://127.0.0.1:{port}");
            state.key = "synthetic-test-key".into();
            state.identity = Some(json!({"provider":"SYNTHETIC_HTTP_TEST_NOT_GEMMA"}));
        }
        let request: Request = serde_json::from_value(json!({"requestId":"macos-dispatch","source":{"id":"synthetic-source","text":"synthetic current turn","submittedAtMs":1},"context":{"revision":"r","purpose":"record","controls":["NO_MORE_QUESTIONS"]}})).unwrap();
        let response = p.run(request);
        p.shutdown();
        server.join().unwrap();
        assert_eq!(response.status, "READY", "{:?}", response.diagnostic);
        assert!(response.request_submitted);
        assert_eq!(response.identity.unwrap()["provider"], "SYNTHETIC_HTTP_TEST_NOT_GEMMA");
        assert!(response.provider_input.is_some());
        assert!(response.raw_output.unwrap().contains("NO_QUESTION"));
    }
    #[test]
    fn placement_requires_actual_log_not_flags() {
        assert!(cuda_evidence("--n-gpu-layers 99").is_none());
        let log =
            "using device CUDA0 (Some NVIDIA GPU)\noffloaded 49/49 layers to GPU\nn_ctx = 4096";
        assert!(cuda_evidence(log).is_some());
        assert!(cuda_evidence(&(log.to_owned() + "\nCUDA fatal")).is_none());
        assert!(cuda_evidence(&log.replace("49/49", "0/49")).is_none());
    }
    #[test]
    fn idle_default_never_loads_or_requires_model() {
        let p = LocalSemanticProvider::default();
        assert_eq!(p.snapshot().status, "NOT_CONFIGURED");
        p.shutdown();
        assert!(!p.snapshot().configured);
    }
    #[test]
    fn lifecycle_flags_are_loopback_offline_and_not_gpu_brand_specific() {
        let args = server_args(std::path::Path::new("selected.gguf"), 32123, Path::new("private-key-file"));
        assert!(args.windows(2).any(|a| a == ["--host", "127.0.0.1"]));
        assert!(args.windows(2).any(|a| a == ["--api-key-file", "private-key-file"]));
        assert!(!args.iter().any(|a| a == "--api-key" || a == "private-secret"));
        assert!(args.contains(&"--offline".into()));
        assert!(!args.iter().any(|a| a.contains("5080")));
    }
    #[test]
    fn temporary_api_key_file_is_private_and_removed_after_use() {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let directory = std::env::temp_dir().join(format!("nous-key-test-{}-{}", std::process::id(), nonce.iter().map(|b| format!("{b:02x}")).collect::<String>()));
        let guard = create_api_key_file(&directory, "private-secret").unwrap();
        assert_eq!(fs::read_to_string(&guard.0).unwrap(), "private-secret\n");
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&directory).unwrap().permissions().mode() & 0o777, 0o700);
            assert_eq!(fs::metadata(&guard.0).unwrap().permissions().mode() & 0o777, 0o600);
        }
        let path = guard.0.clone();
        drop(guard);
        assert!(!path.exists());
        fs::remove_dir(directory).unwrap();
    }
    #[test]
    fn context_does_not_leak_declines_gold_or_history() {
        let r:Request=serde_json::from_value(json!({"requestId":"r","source":{"id":"source","text":"raw words","submittedAtMs":1},"context":{"revision":"r","purpose":"record","controls":["ALLOW_CLARIFICATION"],"declinedUnknownIds":["private"],"withdrawnInferenceIds":["private"]}})).unwrap();
        assert!(valid_request(&r));
        let visible: Value =
            serde_json::from_str(payload(&r)["messages"][1]["content"].as_str().unwrap()).unwrap();
        assert_eq!(visible.as_object().unwrap().len(), 4);
        assert!(!visible.to_string().contains("private"));
    }
    #[test]
    fn cancellation_before_worker_dispatch_never_starts_a_model() {
        let p = LocalSemanticProvider::default();
        p.cancel("early");
        let r:Request=serde_json::from_value(json!({"requestId":"early","source":{"id":"source","text":"raw words","submittedAtMs":1},"context":{"revision":"r","purpose":"record","controls":["ALLOW_CLARIFICATION"]}})).unwrap();
        assert_eq!(p.run(r).status, "CANCELLED");
        assert!(p.inner.lock().unwrap().child.is_none());
    }
    #[test]
    fn missing_assets_and_unconfigured_provider_are_safe() {
        let p = LocalSemanticProvider::default();
        assert!(p
            .configure(
                PathBuf::from("nonexistent/llama-server.exe"),
                PathBuf::from("nonexistent/model.gguf")
            )
            .is_err());
        let r:Request=serde_json::from_value(json!({"requestId":"r","source":{"id":"source","text":"raw words","submittedAtMs":1},"context":{"revision":"r","purpose":"record","controls":["ALLOW_CLARIFICATION"]}})).unwrap();
        assert_eq!(p.run(r).status, "NOT_CONFIGURED");
        assert!(p.inner.lock().unwrap().child.is_none());
    }
    #[test]
    fn cancellation_only_kills_matching_owned_request() {
        let p = LocalSemanticProvider::default();
        let flag = Arc::new(AtomicBool::new(false));
        p.inner.lock().unwrap().active = Some(("active".into(), flag.clone()));
        p.cancel("different");
        assert!(!flag.load(Ordering::SeqCst));
        p.cancel("active");
        assert!(flag.load(Ordering::SeqCst));
    }
    #[test]
    #[ignore = "Explicit one-turn native engineering smoke; not qualification or old corpus"]
    fn experimental_live_current_turn() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap();
        let p = LocalSemanticProvider::default();
        p.configure(root.join("experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),root.join("experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let r:Request=serde_json::from_value(json!({"requestId":"task023-engineering-smoke","source":{"id":"task023-engineering-source","text":"我今天把花盆搬到了窗边，那里上午有阳光。","submittedAtMs":1},"context":{"revision":"task023-smoke","purpose":"record","controls":["ALLOW_CLARIFICATION"]}})).unwrap();
        let response = p.run(r);
        p.shutdown();
        assert!(p.inner.lock().unwrap().child.is_none());
        let evidence = json!({"scope":"ONE_CURRENT_TURN_NATIVE_ENGINEERING_SMOKE_NOT_BENCHMARK","synthetic_engineering_input":true,"raw_source_save_tested_separately":true,"response":response,"owned_child_stopped":true});
        let out =
            root.join("experiments/semantic-provider-integration-v1/NATIVE_ENGINEERING_SMOKE.json");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(out)
            .unwrap();
        use std::io::Write;
        file.write_all(serde_json::to_string_pretty(&evidence).unwrap().as_bytes())
            .unwrap();
        assert_eq!(
            response.status,
            "READY",
            "{}",
            response.diagnostic.unwrap_or_default()
        );
        assert!(serde_json::from_str::<Value>(response.raw_output.as_ref().unwrap()).is_ok());
    }

    #[test]
    #[ignore = "Task035 explicitly requested local CUDA semantic regression; synthetic sources only"]
    fn task035_live_semantic_regression() {
        let root=Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let cases:Value=serde_json::from_str(include_str!("../../tests/task035-semantic-cases.json")).unwrap();
        let p=LocalSemanticProvider::default();
        p.set_secret_dir(root.join("work/task035/provider-secrets"));
        p.configure(root.join("experiments/task-018-qualification/runtime/bin/llama-b11146-cuda13.4/llama-server.exe"),root.join("experiments/task-018-qualification/runtime/models/C/gemma-4-12b-it-qat-q4_0.gguf")).unwrap();
        let mut results=vec![];
        for case in cases["cases"].as_array().unwrap() {
            let id=format!("task035-{}",case["id"].as_str().unwrap());
            let r:Request=serde_json::from_value(json!({"requestId":id,"source":{"id":id,"text":case["text"],"submittedAtMs":1791676800000_i64},"context":{"revision":"task035","purpose":"record","goal":case["goal"].as_str().unwrap_or("Understand the explicit statement, preserving uncertainty and endorsement."),"controls":["NO_MORE_QUESTIONS"]}})).unwrap();
            let response=p.run(r);
            results.push(json!({"id":case["id"],"expected":case["expected"],"response":response}));
            fs::write(root.join("work/task035/semantic-live-results.json"),serde_json::to_vec_pretty(&json!({"syntheticOnly":true,"results":results})).unwrap()).unwrap();
        }
        p.shutdown();
        assert!(results.iter().all(|r|r["response"]["status"]=="READY"));
    }
}

#[cfg(test)]
#[path="task050_provider_tests.rs"]
mod task050_provider_tests;

#[cfg(test)]
#[path = "../../experiments/cognitive-semantic-v1/production_baseline.rs"]
mod cognitive_production_baseline;

#[cfg(all(test, windows))]
#[path = "task104_cuda_tests.rs"]
mod task104_cuda_tests;

include!("cognitive_v2_provider.inc.rs");
