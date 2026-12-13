use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

use crate::domain::session::{SessionOutcome, TimerMode, TimerSnapshot};
use crate::errors::AppError;
use crate::services::timer_service::TimerService;

fn emit_status(app: &AppHandle, snapshot: &TimerSnapshot) {
    let _ = app.emit("timer://status", snapshot);
}

#[tauri::command]
pub fn timer_start(
    mode: TimerMode,
    duration_seconds: u64,
    task_id: Option<String>,
    task_title: Option<String>,
    app: AppHandle,
    timer: State<'_, Arc<TimerService>>,
) -> Result<TimerSnapshot, AppError> {
    let snapshot = timer.start(mode, duration_seconds, task_id, task_title)?;
    emit_status(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn timer_pause(app: AppHandle, timer: State<'_, Arc<TimerService>>) -> Result<TimerSnapshot, AppError> {
    let snapshot = timer.pause()?;
    emit_status(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn timer_resume(app: AppHandle, timer: State<'_, Arc<TimerService>>) -> Result<TimerSnapshot, AppError> {
    let snapshot = timer.resume()?;
    emit_status(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn timer_stop(
    outcome: SessionOutcome,
    note: Option<String>,
    app: AppHandle,
    timer: State<'_, Arc<TimerService>>,
) -> Result<TimerSnapshot, AppError> {
    let snapshot = timer.stop(outcome, note)?;
    emit_status(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn timer_reset(app: AppHandle, timer: State<'_, Arc<TimerService>>) -> Result<TimerSnapshot, AppError> {
    let snapshot = timer.reset()?;
    emit_status(&app, &snapshot);
    Ok(snapshot)
}

#[tauri::command]
pub fn timer_get_state(timer: State<'_, Arc<TimerService>>) -> TimerSnapshot {
    timer.get_state()
}

#[tauri::command]
pub fn task_focus_metrics(task_id: String, timer: State<'_, Arc<TimerService>>) -> Result<crate::domain::session::TaskFocusMetrics, AppError> {
    let id = uuid::Uuid::parse_str(&task_id).map_err(|_| AppError::invalid_file_name("ID task tidak valid."))?;
    timer.task_focus_metrics(id)
}
