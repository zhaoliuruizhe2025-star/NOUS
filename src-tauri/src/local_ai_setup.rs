//! Explicit, fixed-source device asset setup. No user record or database content enters a request.
use reqwest::blocking::Client;
use reqwest::header::{CONTENT_RANGE, RANGE};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{fs::{self, File, OpenOptions}, io::{Read, Write}, path::{Path, PathBuf}, process::Command, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}};
use tauri::{AppHandle, Manager, State};

const MODEL_SIZE: u64 = 6_975_879_296;
const MODEL_SHA: &str = "93567e57a8fe10b23569b9d9ec38cd005deedf71e29477c421a4b83f418a538b";
const MODEL_URL: &str = "https://huggingface.co/google/gemma-4-12B-it-qat-q4_0-gguf/resolve/29d0977/gemma-4-12b-it-qat-q4_0.gguf";
const RUNTIME_SIZE: u64 = 149_758_833;
const RUNTIME_SHA: &str = "b1866c0ce76bc7bfb0c24b33e9a37e9669f1be18539b12c74ce361f81c41f047";
const RUNTIME_URL: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b11146/llama-b11146-bin-win-cuda-13.4-x64.zip";
const CUDA_SIZE: u64 = 423_535_356;
const CUDA_SHA: &str = "738f8c251ac22b70c3ae6f83a10cf222725df0395246a2cf58f32bdb85fbe668";
const CUDA_URL: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b11146/cudart-llama-bin-win-cuda-13.4-x64.zip";
const RUNTIME_FILES: &str = include_str!("../resources/runtime-b11146-cuda13.4.sha256.json");
#[cfg(target_os = "macos")] const METAL_SIZE: u64 = 11_189_714;
#[cfg(target_os = "macos")] const METAL_SHA: &str = "1ad3f9eff80edb9dbef4259ad564d1720612ef7eea48fa4afed0e54f5f3d5711";
#[cfg(target_os = "macos")] const METAL_URL: &str = "https://github.com/ggml-org/llama.cpp/releases/download/b11146/llama-b11146-bin-macos-arm64.tar.gz";
const METAL_FILES: &str = include_str!("../resources/runtime-b11146-metal.sha256.json");

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetupPlan {
    supported: bool, reason: Option<&'static str>, model_bytes: u64, runtime_bytes: u64,
    required_free_bytes: u64, available_disk_bytes: u64, gpu_name: Option<String>,
    vram_mib: Option<u64>, model_present: bool, runtime_present: bool,
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SetupStatus {
    stage: &'static str, downloaded_bytes: u64, total_bytes: u64, error: Option<String>,
}
impl Default for SetupStatus {
    fn default() -> Self { Self { stage: "IDLE", downloaded_bytes: 0, total_bytes: 0, error: None } }
}
#[derive(Clone, Default)]
pub(crate) struct LocalAiSetup { status: Arc<Mutex<SetupStatus>>, cancel: Arc<AtomicBool> }
impl LocalAiSetup {
    fn update(&self, stage: &'static str, downloaded: u64, total: u64, error: Option<String>) {
        if let Ok(mut state) = self.status.lock() { *state = SetupStatus { stage, downloaded_bytes: downloaded, total_bytes: total, error }; }
    }
    fn cancelled(&self) -> Result<(), String> { if self.cancel.load(Ordering::SeqCst) { Err("CANCELLED".into()) } else { Ok(()) } }
}
struct Asset { url: &'static str, file: &'static str, size: u64, sha: &'static str, stage: &'static str }
const MODEL: Asset = Asset { url: MODEL_URL, file: "gemma-4-12b-it-qat-q4_0.gguf", size: MODEL_SIZE, sha: MODEL_SHA, stage: "DOWNLOADING_MODEL" };
const RUNTIME: Asset = Asset { url: RUNTIME_URL, file: "llama-b11146-bin-win-cuda-13.4-x64.zip", size: RUNTIME_SIZE, sha: RUNTIME_SHA, stage: "DOWNLOADING_RUNTIME" };
const CUDA: Asset = Asset { url: CUDA_URL, file: "cudart-llama-bin-win-cuda-13.4-x64.zip", size: CUDA_SIZE, sha: CUDA_SHA, stage: "DOWNLOADING_RUNTIME" };
#[cfg(target_os = "macos")] const METAL: Asset = Asset { url: METAL_URL, file: "llama-b11146-bin-macos-arm64.tar.gz", size: METAL_SIZE, sha: METAL_SHA, stage: "DOWNLOADING_RUNTIME" };

fn asset_root(app: &AppHandle) -> Result<PathBuf, String> {
    // Model/runtime storage is independent of the com.nous.beta SQLite directory.
    #[cfg(feature="isolated-qa")]
    if app.config().identifier == "com.nous.isolated-qa" {
        let session = app.try_state::<crate::qa_isolation::SessionDirectory>()
            .ok_or("QA_ASSET_SESSION_REQUIRED")?;
        return Ok(session.0.join("local-ai"));
    }
    #[cfg(debug_assertions)]
    if app.config().identifier == "com.nous.local-ai-setup-preview" {
        return Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent().ok_or("ASSET_DIRECTORY_UNAVAILABLE")?
            .join("work/local-ai-setup-preview/assets"));
    }
    #[cfg(debug_assertions)]
    if app.config().identifier == "com.nous.first-experience-preview" {
        return Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent().ok_or("ASSET_DIRECTORY_UNAVAILABLE")?
            .join("work/first-experience-preview/local-ai"));
    }
    Ok(app.path().local_data_dir().map_err(|_| "ASSET_DIRECTORY_UNAVAILABLE")?.join("NOUS").join("local-ai"))
}
fn digest_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|_| "FILE_UNAVAILABLE")?;
    let mut hash = Sha256::new(); let mut buffer = vec![0u8; 1024 * 1024];
    loop { let n = file.read(&mut buffer).map_err(|_| "FILE_READ_FAILED")?; if n == 0 { break; } hash.update(&buffer[..n]); }
    Ok(format!("{:x}", hash.finalize()))
}
fn verified(path: &Path, size: u64, hash: &str) -> bool {
    path.metadata().is_ok_and(|m| m.is_file() && m.len() == size) && digest_file(path).is_ok_and(|d| d == hash)
}
fn managed_runtime_valid(directory: &Path, manifest_text: &str) -> bool {
    let Ok(manifest) = serde_json::from_str::<serde_json::Value>(manifest_text) else { return false; };
    let Some(files) = manifest["files"].as_object() else { return false; };
    files.iter().all(|(name, hash)| {
        !name.contains(['/', '\\']) && hash.as_str().is_some_and(|expected| digest_file(&directory.join(name)).is_ok_and(|actual| actual == expected))
    })
}
pub(crate) fn verify_managed_runtime_companions(exe: &Path) -> Result<(), String> {
    if exe.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("b11146-cuda13.4")
        && !managed_runtime_valid(exe.parent().ok_or("RUNTIME_HASH_MISMATCH")?, RUNTIME_FILES) {
        return Err("RUNTIME_HASH_MISMATCH".into());
    }
    if exe.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()) == Some("b11146-metal")
        && !managed_runtime_valid(exe.parent().ok_or("RUNTIME_HASH_MISMATCH")?, METAL_FILES) {
        return Err("RUNTIME_HASH_MISMATCH".into());
    }
    Ok(())
}
#[cfg(windows)]
fn gpu() -> Result<(String, u64), &'static str> {
    // A fixed vendor utility query only; no shell or user-provided command is executed.
    let output = Command::new("nvidia-smi.exe")
        .args(["--query-gpu=name,memory.total,memory.free", "--format=csv,noheader,nounits"])
        .output().map_err(|_| "NVIDIA_DRIVER_UNAVAILABLE")?;
    if !output.status.success() { return Err("NVIDIA_DRIVER_UNAVAILABLE"); }
    let text = String::from_utf8(output.stdout).map_err(|_| "GPU_QUERY_FAILED")?;
    let row = text.lines().next().ok_or("GPU_QUERY_FAILED")?;
    let parts: Vec<_> = row.split(',').map(str::trim).collect();
    if parts.len() != 3 { return Err("GPU_QUERY_FAILED"); }
    let total: u64 = parts[1].parse().map_err(|_| "GPU_QUERY_FAILED")?;
    let free: u64 = parts[2].parse().map_err(|_| "GPU_QUERY_FAILED")?;
    if total < 15_000 || free < 8_000 { return Err("INSUFFICIENT_GPU_MEMORY"); }
    Ok((parts[0].to_owned(), total))
}
#[cfg(target_os = "macos")]
fn gpu() -> Result<(String, u64), &'static str> {
    let arch = Command::new("/usr/sbin/sysctl").args(["-n", "hw.optional.arm64"]).output().map_err(|_| "APPLE_SILICON_REQUIRED")?;
    if !arch.status.success() || String::from_utf8_lossy(&arch.stdout).trim() != "1" { return Err("APPLE_SILICON_REQUIRED"); }
    let memory = Command::new("/usr/sbin/sysctl").args(["-n", "hw.memsize"]).output().map_err(|_| "MEMORY_QUERY_FAILED")?;
    let bytes: u64 = String::from_utf8(memory.stdout).map_err(|_| "MEMORY_QUERY_FAILED")?.trim().parse().map_err(|_| "MEMORY_QUERY_FAILED")?;
    if bytes < 24_000_000_000 { return Err("INSUFFICIENT_GPU_MEMORY"); }
    Ok(("Apple Silicon · Metal candidate".into(), bytes / 1_048_576))
}
#[cfg(not(any(windows,target_os = "macos")))]
fn gpu() -> Result<(String, u64), &'static str> { Err("PLATFORM_RUNTIME_NOT_VALIDATED") }

fn plan(app: &AppHandle) -> Result<SetupPlan, String> {
    let root = asset_root(app)?;
    fs::create_dir_all(&root).map_err(|_| "ASSET_DIRECTORY_UNAVAILABLE")?;
    let model_present = verified(&root.join("models").join(MODEL.file), MODEL.size, MODEL.sha);
    #[cfg(windows)]
    let (runtime_present, runtime_bytes) = (managed_runtime_valid(&root.join("runtimes").join("b11146-cuda13.4"), RUNTIME_FILES), RUNTIME_SIZE + CUDA_SIZE);
    #[cfg(target_os = "macos")]
    let (runtime_present, runtime_bytes) = (managed_runtime_valid(&root.join("runtimes").join("b11146-metal"), METAL_FILES), METAL_SIZE);
    #[cfg(not(any(windows,target_os = "macos")))]
    let (runtime_present, runtime_bytes) = (false, 0);
    let required = (if model_present { 0 } else { MODEL_SIZE })
        + (if runtime_present { 0 } else { runtime_bytes + 900_000_000 })
        + 2_000_000_000;
    let disk = fs2::available_space(&root).map_err(|_| "DISK_CHECK_FAILED")?;
    let hardware = gpu();
    let reason = match &hardware { Err(e) => Some(*e), Ok(_) if disk < required => Some("INSUFFICIENT_DISK_SPACE"), Ok(_) => None };
    Ok(SetupPlan { supported: reason.is_none(), reason, model_bytes: MODEL_SIZE,
        runtime_bytes, required_free_bytes: required,
        available_disk_bytes: disk, gpu_name: hardware.as_ref().ok().map(|v| v.0.clone()),
        vram_mib: hardware.ok().map(|v| v.1), model_present, runtime_present })
}
#[tauri::command]
pub(crate) async fn local_ai_setup_plan(app: AppHandle) -> Result<SetupPlan, String> {
    tauri::async_runtime::spawn_blocking(move || plan(&app)).await.map_err(|_| "SETUP_CHECK_FAILED".to_owned())?
}
#[tauri::command]
pub(crate) fn local_ai_setup_status(setup: State<'_, LocalAiSetup>) -> SetupStatus { setup.status.lock().map(|s| s.clone()).unwrap_or_default() }
#[tauri::command]
pub(crate) fn cancel_local_ai_setup(setup: State<'_, LocalAiSetup>) { setup.cancel.store(true, Ordering::SeqCst); }
#[tauri::command]
pub(crate) fn acknowledge_local_ai_setup(setup: State<'_, LocalAiSetup>) {
    if let Ok(mut status) = setup.status.lock() { if status.stage == "READY" { *status = SetupStatus::default(); } }
}

fn client() -> Result<Client, String> {
    Client::builder().redirect(reqwest::redirect::Policy::custom(|attempt| {
        let host = attempt.url().host_str().unwrap_or("");
        if attempt.previous().len() < 6 && attempt.url().scheme() == "https" &&
            (["huggingface.co", "cdn-lfs.huggingface.co", "cas-bridge.xethub.hf.co", "github.com", "release-assets.githubusercontent.com"].contains(&host)
                || host.ends_with(".cdn.hf.co")) {
            attempt.follow()
        } else { attempt.stop() }
    })).timeout(std::time::Duration::from_secs(90)).build().map_err(|_| "DOWNLOAD_CLIENT_FAILED".into())
}
fn open_partial(path: &Path, resume: bool) -> Result<File, String> {
    for attempt in 0..5 {
        match OpenOptions::new().create(true).write(true).truncate(!resume).append(resume).open(path) {
            Ok(file) => return Ok(file),
            Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied && attempt < 4 => std::thread::sleep(std::time::Duration::from_millis(50)),
            Err(_) => return Err("PARTIAL_FILE_UNAVAILABLE".into()),
        }
    }
    Err("PARTIAL_FILE_UNAVAILABLE".into())
}
fn download(asset: &Asset, directory: &Path, client: &Client, setup: &LocalAiSetup, base: u64, total: u64) -> Result<PathBuf, String> {
    fs::create_dir_all(directory).map_err(|_| "ASSET_DIRECTORY_UNAVAILABLE")?;
    let final_path = directory.join(asset.file);
    if verified(&final_path, asset.size, asset.sha) { setup.update(asset.stage, base + asset.size, total, None); return Ok(final_path); }
    let part = directory.join(format!("{}.part", asset.file));
    let mut offset = part.metadata().map(|m| m.len()).unwrap_or(0);
    if offset > asset.size { fs::remove_file(&part).map_err(|_| "PARTIAL_FILE_INVALID")?; offset = 0; }
    setup.cancelled()?;
    let mut request = client.get(asset.url);
    if offset > 0 { request = request.header(RANGE, format!("bytes={offset}-")); }
    let mut response = request.send().map_err(|_| "DOWNLOAD_INTERRUPTED")?;
    if response.status().as_u16() == 206 {
        let expected = format!("bytes {offset}-");
        if offset == 0 || !response.headers().get(CONTENT_RANGE).and_then(|h| h.to_str().ok()).is_some_and(|h| h.starts_with(&expected)) { return Err("RESUME_RESPONSE_INVALID".into()); }
    } else if response.status().is_success() {
        offset = 0; // Server did not honor Range; safely restart instead of appending.
    } else { return Err("DOWNLOAD_UNAVAILABLE".into()); }
    let mut file = open_partial(&part, offset > 0)?;
    let mut done = offset; let mut buffer = vec![0u8; 1024 * 1024];
    loop {
        setup.cancelled()?;
        let n = response.read(&mut buffer).map_err(|_| "DOWNLOAD_INTERRUPTED")?;
        if n == 0 { break; }
        done = done.checked_add(n as u64).ok_or("DOWNLOAD_SIZE_INVALID")?;
        if done > asset.size { return Err("DOWNLOAD_SIZE_INVALID".into()); }
        file.write_all(&buffer[..n]).map_err(|_| "DISK_WRITE_FAILED")?;
        setup.update(asset.stage, base + done, total, None);
    }
    file.sync_all().map_err(|_| "DISK_WRITE_FAILED")?;
    if done != asset.size { return Err("DOWNLOAD_INTERRUPTED".into()); }
    setup.update("VERIFYING", base + done, total, None);
    if digest_file(&part)? != asset.sha { fs::remove_file(&part).ok(); return Err("DOWNLOAD_HASH_MISMATCH".into()); }
    if final_path.exists() { fs::remove_file(&final_path).map_err(|_| "OLD_ASSET_UNAVAILABLE")?; }
    fs::rename(&part, &final_path).map_err(|_| "ASSET_COMMIT_FAILED")?;
    Ok(final_path)
}
fn extract_flat(archive: &Path, directory: &Path, setup: &LocalAiSetup) -> Result<(), String> {
    let mut zip = zip::ZipArchive::new(File::open(archive).map_err(|_| "RUNTIME_ARCHIVE_UNAVAILABLE")?).map_err(|_| "RUNTIME_ARCHIVE_INVALID")?;
    for index in 0..zip.len() {
        setup.cancelled()?;
        let mut entry = zip.by_index(index).map_err(|_| "RUNTIME_ARCHIVE_INVALID")?;
        if entry.is_dir() { continue; }
        let name = entry.name();
        if name.contains(['/', '\\']) || name == "." || name == ".." { return Err("RUNTIME_ARCHIVE_INVALID".into()); }
        let path = directory.join(name);
        let mut output = File::create(path).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
        std::io::copy(&mut entry, &mut output).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
        output.sync_all().map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
    }
    Ok(())
}
#[cfg(any(target_os = "macos", test))]
fn extract_metal(archive: &Path, directory: &Path, setup: &LocalAiSetup) -> Result<(), String> {
    #[cfg(unix)] use std::os::unix::fs::PermissionsExt;
    let file = File::open(archive).map_err(|_| "RUNTIME_ARCHIVE_UNAVAILABLE")?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
    let mut aliases = Vec::new();
    for item in tar.entries().map_err(|_| "RUNTIME_ARCHIVE_INVALID")? {
        setup.cancelled()?;
        let mut entry = item.map_err(|_| "RUNTIME_ARCHIVE_INVALID")?;
        let path = entry.path().map_err(|_| "RUNTIME_ARCHIVE_INVALID")?.into_owned();
        let parts: Vec<_> = path.components().collect();
        if parts.len() == 1 && path == Path::new("llama-b11146") { continue; }
        if parts.len() != 2 || parts[0].as_os_str() != "llama-b11146" { return Err("RUNTIME_ARCHIVE_INVALID".into()); }
        let name = parts[1].as_os_str().to_str().ok_or("RUNTIME_ARCHIVE_INVALID")?;
        if name == "." || name == ".." || name.contains(['/', '\\']) { return Err("RUNTIME_ARCHIVE_INVALID".into()); }
        if entry.header().entry_type().is_file() {
            let output_path = directory.join(name);
            let mut output = File::create(&output_path).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
            std::io::copy(&mut entry, &mut output).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
            output.sync_all().map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
            #[cfg(unix)] if name == "llama-server" { fs::set_permissions(output_path, fs::Permissions::from_mode(0o755)).map_err(|_| "RUNTIME_EXTRACT_FAILED")?; }
            #[cfg(not(unix))] let _ = output_path;
        } else if entry.header().entry_type().is_symlink() {
            let target = entry.link_name().map_err(|_| "RUNTIME_ARCHIVE_INVALID")?.ok_or("RUNTIME_ARCHIVE_INVALID")?;
            let target = target.to_str().ok_or("RUNTIME_ARCHIVE_INVALID")?;
            if target.contains(['/', '\\']) || target == "." || target == ".." { return Err("RUNTIME_ARCHIVE_INVALID".into()); }
            aliases.push((name.to_owned(), target.to_owned()));
        } else { return Err("RUNTIME_ARCHIVE_INVALID".into()); }
    }
    // Copies avoid creating filesystem links from an archive; the pinned file manifest
    // checks every resolved alias before the executable is ever configured.
    for _ in 0..aliases.len() {
        let mut pending = Vec::new();
        let mut progressed = false;
        for (name, target) in aliases {
            if directory.join(&target).is_file() {
                fs::copy(directory.join(target), directory.join(name)).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
                progressed = true;
            } else { pending.push((name, target)); }
        }
        if pending.is_empty() { return Ok(()); }
        if !progressed { return Err("RUNTIME_ARCHIVE_INVALID".into()); }
        aliases = pending;
    }
    Err("RUNTIME_ARCHIVE_INVALID".into())
}
fn install(app: &AppHandle, setup: &LocalAiSetup) -> Result<(PathBuf, PathBuf), String> {
    let checked = plan(app)?;
    if !checked.supported { return Err(checked.reason.unwrap_or("UNSUPPORTED_DEVICE").into()); }
    let root = asset_root(app)?;
    let downloads = root.join("downloads"); let models = root.join("models");
    #[cfg(windows)] let runtime_dir = root.join("runtimes").join("b11146-cuda13.4");
    #[cfg(target_os = "macos")] let runtime_dir = root.join("runtimes").join("b11146-metal");
    #[cfg(not(any(windows,target_os = "macos")))] let runtime_dir = root.join("runtimes").join("unsupported");
    #[cfg(windows)] let total = MODEL_SIZE + RUNTIME_SIZE + CUDA_SIZE;
    #[cfg(target_os = "macos")] let total = MODEL_SIZE + METAL_SIZE;
    #[cfg(not(any(windows,target_os = "macos")))] let total = MODEL_SIZE;
    let http = client()?;
    let model = download(&MODEL, &models, &http, setup, 0, total)?;
    #[cfg(windows)]
    if !managed_runtime_valid(&runtime_dir, RUNTIME_FILES) {
        let server_zip = download(&RUNTIME, &downloads, &http, setup, MODEL_SIZE, total)?;
        let cuda_zip = download(&CUDA, &downloads, &http, setup, MODEL_SIZE + RUNTIME_SIZE, total)?;
        setup.update("EXTRACTING", total, total, None);
        let pending = runtime_dir.with_extension("pending");
        if pending.exists() { fs::remove_dir_all(&pending).map_err(|_| "RUNTIME_EXTRACT_FAILED")?; }
        fs::create_dir_all(&pending).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
        extract_flat(&server_zip, &pending, setup)?;
        extract_flat(&cuda_zip, &pending, setup)?;
        if !managed_runtime_valid(&pending, RUNTIME_FILES) { return Err("RUNTIME_HASH_MISMATCH".into()); }
        if runtime_dir.exists() { fs::remove_dir_all(&runtime_dir).map_err(|_| "OLD_RUNTIME_UNAVAILABLE")?; }
        fs::rename(&pending, &runtime_dir).map_err(|_| "RUNTIME_COMMIT_FAILED")?;
    }
    #[cfg(target_os = "macos")]
    if !managed_runtime_valid(&runtime_dir, METAL_FILES) {
        let archive = download(&METAL, &downloads, &http, setup, MODEL_SIZE, total)?;
        setup.update("EXTRACTING", total, total, None);
        let pending = runtime_dir.with_extension("pending");
        if pending.exists() { fs::remove_dir_all(&pending).map_err(|_| "RUNTIME_EXTRACT_FAILED")?; }
        fs::create_dir_all(&pending).map_err(|_| "RUNTIME_EXTRACT_FAILED")?;
        extract_metal(&archive, &pending, setup)?;
        if !managed_runtime_valid(&pending, METAL_FILES) { return Err("RUNTIME_HASH_MISMATCH".into()); }
        if runtime_dir.exists() { fs::remove_dir_all(&runtime_dir).map_err(|_| "OLD_RUNTIME_UNAVAILABLE")?; }
        fs::rename(&pending, &runtime_dir).map_err(|_| "RUNTIME_COMMIT_FAILED")?;
    }
    #[cfg(windows)] { Ok((runtime_dir.join("llama-server.exe"), model)) }
    #[cfg(target_os = "macos")] { Ok((runtime_dir.join("llama-server"), model)) }
    #[cfg(not(any(windows,target_os = "macos")))] { Err("PLATFORM_RUNTIME_NOT_VALIDATED".into()) }
}
#[tauri::command]
pub(crate) async fn start_local_ai_setup(app: AppHandle, setup: State<'_, LocalAiSetup>) -> Result<(), String> {
    let setup = setup.inner().clone();
    {
        let mut state = setup.status.lock().map_err(|_| "SETUP_BUSY")?;
        if !matches!(state.stage, "IDLE" | "FAILED" | "CANCELLED" | "READY") { return Err("SETUP_BUSY".into()); }
        *state = SetupStatus { stage: "CHECKING", ..SetupStatus::default() };
    }
    setup.cancel.store(false, Ordering::SeqCst);
    tauri::async_runtime::spawn(async move {
        let host = app.clone(); let worker = setup.clone();
        let result = tauri::async_runtime::spawn_blocking(move || {
            let (exe, model) = install(&host, &worker)?;
            worker.cancelled()?;
            worker.update("CONFIGURING", 1, 1, None);
            crate::model_profile::confirm_profile_assets(&host, exe, model)?;
            Ok::<(), String>(())
        }).await.map_err(|_| "SETUP_FAILED".to_owned()).and_then(|v| v);
        match result {
            Ok(()) => {
                // This setting is local SQLite metadata, never an existing experience rewrite.
                let enabled = crate::beta_loop::set_enabled(app.state::<crate::persistence::SharedSqlitePool>().inner(), Some(true)).await;
                if enabled.is_err() { setup.update("FAILED", 0, 0, Some("SETTING_UNAVAILABLE".into())); return; }
                setup.update("STARTING", 1, 1, None);
                let provider = app.state::<crate::semantic_provider::LocalSemanticProvider>().inner().clone();
                let warmed = tauri::async_runtime::spawn_blocking(move || provider.warm()).await;
                if warmed.is_ok_and(|s| s.status == "READY") { setup.update("READY", 1, 1, None); }
                else { setup.update("FAILED", 0, 0, Some("MODEL_START_FAILED".into())); }
            }
            Err(error) => setup.update(if error == "CANCELLED" { "CANCELLED" } else { "FAILED" }, 0, 0, Some(error)),
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{net::TcpListener, thread, time::{SystemTime, UNIX_EPOCH}};
    fn test_dir() -> PathBuf {
        let path = std::env::temp_dir().join(format!("nous-asset-test-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        fs::create_dir_all(&path).unwrap(); path
    }
    #[test] fn official_asset_identity_is_pinned_and_separate_from_user_data() {
        assert_eq!(MODEL_SIZE, 6_975_879_296); assert_eq!(RUNTIME_SIZE + CUDA_SIZE, 573_294_189);
        assert!(MODEL_URL.starts_with("https://huggingface.co/google/"));
        assert!(RUNTIME_URL.contains("/b11146/"));
        assert!(!RUNTIME_FILES.contains("nous.db"));
    }
    #[test] fn extracted_runtime_manifest_contains_the_executable_and_cuda_libraries() {
        let manifest: serde_json::Value = serde_json::from_str(RUNTIME_FILES).unwrap();
        for name in ["llama-server.exe", "ggml-cuda.dll", "cudart64_13.dll", "cublas64_13.dll", "cublasLt64_13.dll"] {
            assert_eq!(manifest["files"][name].as_str().unwrap().len(), 64);
        }
    }
    #[test] fn incomplete_file_is_never_treated_as_ready() {
        let path = std::env::temp_dir().join(format!("nous-incomplete-model-{}", std::process::id()));
        fs::write(&path, b"partial").unwrap();
        assert!(!verified(&path, MODEL_SIZE, MODEL_SHA));
        fs::remove_file(path).unwrap();
    }
    #[test] fn interrupted_download_resumes_and_only_then_commits() {
        let dir = test_dir();
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url: &'static str = Box::leak(format!("http://{}/asset", server.local_addr().unwrap()).into_boxed_str());
        let payload = b"verified-test-content";
        let sha: &'static str = Box::leak(format!("{:x}", Sha256::digest(payload)).into_boxed_str());
        let asset = Asset { url, file: "tiny.gguf", size: payload.len() as u64, sha, stage: "DOWNLOADING_MODEL" };
        let setup = LocalAiSetup::default();
        let handle = thread::spawn(move || {
            for (status, body) in [("200 OK", &payload[..8]), ("206 Partial Content", &payload[8..])] {
                let (mut stream, _) = server.accept().unwrap();
                let mut request = [0u8; 2048]; let size = stream.read(&mut request).unwrap();
                let message = String::from_utf8_lossy(&request[..size]);
                if status.starts_with("206") { assert!(message.contains("Range: bytes=8-") || message.contains("range: bytes=8-")); }
                write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n", body.len(), if status.starts_with("206") { format!("Content-Range: bytes 8-{}/{}\r\n", payload.len()-1, payload.len()) } else { String::new() }).unwrap();
                stream.write_all(body).unwrap();
            }
        });
        let http = Client::new();
        assert_eq!(download(&asset, &dir, &http, &setup, 0, asset.size).unwrap_err(), "DOWNLOAD_INTERRUPTED");
        assert!(!dir.join(asset.file).exists());
        assert_eq!(fs::read(dir.join("tiny.gguf.part")).unwrap(), &payload[..8]);
        let result = download(&asset, &dir, &http, &setup, 0, asset.size).unwrap();
        assert_eq!(fs::read(result).unwrap(), payload);
        handle.join().unwrap(); fs::remove_dir_all(dir).unwrap();
    }
    #[test] fn corrupt_asset_is_never_promoted_to_final_path() {
        let dir = test_dir();
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url: &'static str = Box::leak(format!("http://{}/asset", server.local_addr().unwrap()).into_boxed_str());
        let asset = Asset { url, file: "tiny.gguf", size: 4, sha: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", stage: "DOWNLOADING_MODEL" };
        let handle = thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap(); let mut request = [0u8; 1024]; let _ = stream.read(&mut request);
            stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nbad!").unwrap();
        });
        assert_eq!(download(&asset, &dir, &Client::new(), &LocalAiSetup::default(), 0, 4).unwrap_err(), "DOWNLOAD_HASH_MISMATCH");
        assert!(!dir.join(asset.file).exists());
        handle.join().unwrap(); fs::remove_dir_all(dir).unwrap();
    }
    #[test] fn metal_archive_extraction_resolves_only_local_aliases() {
        let dir = test_dir(); let archive = dir.join("runtime.tar.gz"); let unpack = dir.join("unpack"); fs::create_dir(&unpack).unwrap();
        {
            let gzip = flate2::write::GzEncoder::new(File::create(&archive).unwrap(), flate2::Compression::default());
            let mut tar = tar::Builder::new(gzip);
            let data = b"native-runtime";
            let mut regular = tar::Header::new_gnu(); regular.set_size(data.len() as u64); regular.set_mode(0o755); regular.set_cksum();
            tar.append_data(&mut regular, "llama-b11146/llama-server", &data[..]).unwrap();
            let mut alias = tar::Header::new_gnu(); alias.set_entry_type(tar::EntryType::Symlink); alias.set_size(0); alias.set_mode(0o644); alias.set_link_name("llama-server").unwrap(); alias.set_cksum();
            tar.append_data(&mut alias, "llama-b11146/llama-server-alias", std::io::empty()).unwrap();
            tar.into_inner().unwrap().finish().unwrap();
        }
        extract_metal(&archive, &unpack, &LocalAiSetup::default()).unwrap();
        assert_eq!(fs::read(unpack.join("llama-server")).unwrap(), b"native-runtime");
        assert_eq!(fs::read(unpack.join("llama-server-alias")).unwrap(), b"native-runtime");
        fs::remove_dir_all(dir).unwrap();
    }
}
