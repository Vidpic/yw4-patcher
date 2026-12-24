#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use nsp_patch::{Error, Keys, Nsp, find};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{State, ipc::Channel};
use yw4_patch::{FORMAT, file_name, german};

#[derive(Default)]
struct Job {
    /// held while a patch is written; a stopped one may still be cleaning up
    working: Mutex<()>,
    /// tells the latest job to stop
    stop: Mutex<Arc<AtomicBool>>,
}

#[derive(Serialize)]
struct Defaults {
    patch: Option<PathBuf>,
    /// files dropped onto the program's icon
    files: Vec<PathBuf>,
}

#[derive(Serialize)]
struct PatchInfo {
    version: String,
    update_name: String,
}

/// Bytes written so far and in total.
#[derive(Clone, Serialize)]
struct Written {
    done: u64,
    total: u64,
}

#[tauri::command]
fn defaults() -> Defaults {
    let files = std::env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .collect();
    Defaults {
        patch: find::patch(FORMAT.extension),
        files,
    }
}

#[tauri::command(async)]
fn patch_info(path: PathBuf) -> Result<PatchInfo, String> {
    let i = FORMAT.open(&path).map_err(german)?.info;
    Ok(PatchInfo {
        version: i.version,
        update_name: i.update_name,
    })
}

/// Is this an NSP file at all? Needs no keys.
#[tauri::command(async)]
fn check_nsp(update: PathBuf) -> Result<(), String> {
    Nsp::open(&update).map(|_| ()).map_err(german)
}

/// Are these keys, and do they open the update, if there is one already?
#[tauri::command(async)]
fn check_keys(keys: PathBuf, update: Option<PathBuf>) -> Result<(), String> {
    let check = || {
        let keys = Keys::load(&keys)?;
        keys.get::<32>("header_key")?;
        if let Some(u) = update {
            Nsp::open(&u)?.check_keys(&keys)?;
        }
        Ok(())
    };
    check().map_err(german)
}

/// Checks the chosen files and suggests where to save the result.
#[tauri::command(async)]
fn check_update(update: PathBuf, patch: PathBuf, keys: PathBuf) -> Result<PathBuf, String> {
    let patch = FORMAT.open(&patch).map_err(german)?;
    let keys = Keys::load(&keys).map_err(german)?;
    patch.check(&update, &keys).map_err(german)?;
    let name = file_name(&patch.info);
    let free = |n: &u32| match n {
        1 => update.with_file_name(&name),
        n => update.with_file_name(name.replace(".nsp", &format!(" ({n}).nsp"))),
    };
    Ok((1..).map(|n| free(&n)).find(|p| !p.exists()).unwrap())
}

#[tauri::command(async)]
fn apply_patch(
    job: State<Job>,
    update: PathBuf,
    patch: PathBuf,
    keys: PathBuf,
    target: PathBuf,
    progress: Channel<Written>,
) -> Result<(), String> {
    let stop = Arc::new(AtomicBool::new(false));
    // whatever ran before has no window any more
    std::mem::replace(&mut *job.stop.lock().unwrap(), stop.clone()).store(true, Ordering::SeqCst);
    let _working = job.working.lock().unwrap();
    let patch = FORMAT.open(&patch).map_err(german)?;
    let keys = Keys::load(&keys).map_err(german)?;
    let mut last = None;
    let written = patch.apply(&update, &keys, &target, &mut |done, total| {
        if stop.load(Ordering::SeqCst) {
            return Err(Error::Cancelled);
        }
        let p = done * 100 / total;
        if last != Some(p) {
            last = Some(p);
            let _ = progress.send(Written { done, total });
        }
        Ok(())
    });
    written.map_err(german)
}

#[tauri::command]
fn stop(job: State<Job>) {
    job.stop.lock().unwrap().store(true, Ordering::SeqCst);
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Job::default())
        .invoke_handler(tauri::generate_handler![
            defaults,
            patch_info,
            check_nsp,
            check_keys,
            check_update,
            apply_patch,
            stop
        ])
        .run(tauri::generate_context!())
        .expect("the window could not be opened");
}
