use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration as StdDuration;

use chrono::{DateTime, Duration, Utc};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use uuid::Uuid;
use serde::{Deserialize, Serialize};

use crate::domain::session::{
    FocusSession, SessionHistoryEvent, SessionOutcome, TaskFocusMetrics, TimerMode, TimerSnapshot, TimerStatus,
};
use crate::errors::AppError;
use crate::repositories::event_repository::EventRepository;

struct TimerState {
    session: Option<FocusSession>,
    status: TimerStatus,
    target_end_time: Option<DateTime<Utc>>,
    paused_at: Option<DateTime<Utc>>,
    paused_remaining: Duration,
    paused_duration: Duration,
}

#[derive(Serialize, Deserialize)]
struct TimerRecovery {
    session: Option<FocusSession>,
    status: TimerStatus,
    target_end_time: Option<DateTime<Utc>>,
    paused_remaining_millis: i64,
    paused_duration_millis: i64,
}

impl Default for TimerState {
    fn default() -> Self {
        Self {
            session: None,
            status: TimerStatus::Idle,
            target_end_time: None,
            paused_at: None,
            paused_remaining: Duration::zero(),
            paused_duration: Duration::zero(),
        }
    }
}

pub struct TimerService {
    state: Mutex<TimerState>,
    event_repository: EventRepository,
    recovery_path: PathBuf,
}

impl TimerService {
    pub fn new(event_repository: EventRepository, app_data_dir: PathBuf) -> Self {
        let recovery_path = app_data_dir.join("timer-recovery.json");
        let state = std::fs::read(&recovery_path).ok()
            .and_then(|bytes| serde_json::from_slice::<TimerRecovery>(&bytes).ok())
            .map(|saved| TimerState {
                session: saved.session,
                status: saved.status,
                target_end_time: saved.target_end_time,
                paused_at: (saved.status == TimerStatus::Paused).then(Utc::now),
                paused_remaining: Duration::milliseconds(saved.paused_remaining_millis.max(0)),
                paused_duration: Duration::milliseconds(saved.paused_duration_millis.max(0)),
            })
            .unwrap_or_default();
        Self { state: Mutex::new(state), event_repository, recovery_path }
    }

    fn persist(&self, state: &TimerState) -> Result<(), AppError> {
        let saved = TimerRecovery {
            session: state.session.clone(), status: state.status,
            target_end_time: state.target_end_time,
            paused_remaining_millis: state.paused_remaining.num_milliseconds(),
            paused_duration_millis: state.paused_duration.num_milliseconds(),
        };
        let bytes = serde_json::to_vec(&saved).map_err(|_| AppError::vault_not_accessible("Tidak dapat menyimpan pemulihan timer."))?;
        if let Some(parent) = self.recovery_path.parent() {
            std::fs::create_dir_all(parent).map_err(|_| AppError::vault_not_accessible("Tidak dapat menyiapkan pemulihan timer."))?;
        }
        let temp = self.recovery_path.with_extension("tmp");
        std::fs::write(&temp, bytes).and_then(|_| std::fs::rename(&temp, &self.recovery_path))
            .map_err(|_| AppError::vault_not_accessible("Tidak dapat menyimpan pemulihan timer."))
    }

    pub fn task_focus_metrics(&self, task_id: Uuid) -> Result<TaskFocusMetrics, AppError> {
        self.event_repository.task_focus_metrics(task_id)
    }

    pub fn start_runtime(self: &Arc<Self>, app: AppHandle) {
        let service = Arc::clone(self);
        thread::spawn(move || {
            let mut previous_status = TimerStatus::Idle;
            loop {
                thread::sleep(StdDuration::from_secs(1));
                let snapshot = service.get_state();
                if snapshot.status != previous_status {
                    let _ = app.emit("timer://status", snapshot.clone());
                    previous_status = snapshot.status;
                } else if snapshot.status == TimerStatus::Running {
                    let _ = app.emit("timer://tick", snapshot.clone());
                }
                if matches!(snapshot.status, TimerStatus::Running | TimerStatus::Paused) {
                    if app.get_webview_window("companion").is_none() {
                        let _ = WebviewWindowBuilder::new(
                            &app,
                            "companion",
                            WebviewUrl::App("index.html?companion=1".into()),
                        )
                        .title("NFDesk Focus")
                        .inner_size(300.0, 260.0)
                        .min_inner_size(280.0, 220.0)
                        .decorations(false)
                        .transparent(true)
                        .always_on_top(true)
                        .skip_taskbar(true)
                        .build();
                    }
                } else if let Some(companion) = app.get_webview_window("companion") {
                    let _ = companion.close();
                }
            }
        });
    }

    pub fn start(
        &self,
        mode: TimerMode,
        duration_seconds: u64,
        task_id: Option<String>,
        task_title: Option<String>,
    ) -> Result<TimerSnapshot, AppError> {
        if duration_seconds == 0 || duration_seconds > 86_400 {
            return Err(AppError::invalid_file_name("Durasi timer harus antara 1 dan 86400 detik."));
        }
        let parsed_task_id = task_id
            .map(|id| {
                let parsed = Uuid::parse_str(&id)
                    .map_err(|_| AppError::invalid_file_name("ID task tidak valid."))?;
                if parsed.get_version() != Some(uuid::Version::Random) {
                    return Err(AppError::invalid_file_name("ID task harus berupa UUID v4."));
                }
                Ok(parsed)
            })
            .transpose()?;
        let normalized_title = task_title.map(|title| title.trim().to_string()).filter(|title| !title.is_empty());

        let mut state = self.state.lock().map_err(|_| AppError::vault_not_accessible("Timer tidak dapat diakses."))?;
        Self::refresh_status(&mut state, Utc::now());
        if state.session.is_some() {
            return Err(AppError::invalid_file_name("Selesaikan sesi timer saat ini sebelum memulai sesi baru."));
        }
        let now = Utc::now();
        state.session = Some(FocusSession {
            session_id: Uuid::new_v4(),
            task_id: parsed_task_id,
            task_title: normalized_title,
            mode,
            planned_duration_seconds: duration_seconds,
            started_at: now,
            pause_count: 0,
            actual_duration_seconds: 0,
            history_recorded: false,
            outcome: None,
            ended_at: None,
            outcome_note: None,
        });
        state.status = TimerStatus::Running;
        state.target_end_time = Some(now + Duration::seconds(duration_seconds as i64));
        state.paused_at = None;
        state.paused_remaining = Duration::zero();
        state.paused_duration = Duration::zero();
        self.persist(&state)?;
        Ok(Self::snapshot(&state, now))
    }

    pub fn pause(&self) -> Result<TimerSnapshot, AppError> {
        let now = Utc::now();
        let mut state = self.lock_state()?;
        Self::refresh_status(&mut state, now);
        if state.status != TimerStatus::Running {
            return Err(AppError::invalid_file_name("Timer tidak sedang berjalan."));
        }
        state.paused_remaining = state.target_end_time.unwrap_or(now) - now;
        state.paused_at = Some(now);
        state.status = TimerStatus::Paused;
        if let Some(session) = state.session.as_mut() {
            session.pause_count += 1;
        }
        self.persist(&state)?;
        Ok(Self::snapshot(&state, now))
    }

    pub fn resume(&self) -> Result<TimerSnapshot, AppError> {
        let now = Utc::now();
        let mut state = self.lock_state()?;
        if state.status != TimerStatus::Paused {
            return Err(AppError::invalid_file_name("Timer tidak sedang dijeda."));
        }
        if let Some(paused_at) = state.paused_at.take() {
            state.paused_duration += now - paused_at;
        }
        state.target_end_time = Some(now + state.paused_remaining);
        state.status = TimerStatus::Running;
        self.persist(&state)?;
        Ok(Self::snapshot(&state, now))
    }

    pub fn stop(&self, outcome: SessionOutcome, note: Option<String>) -> Result<TimerSnapshot, AppError> {
        let now = Utc::now();
        let mut state = self.lock_state()?;
        Self::refresh_status(&mut state, now);
        let note = note.map(|value| value.trim().to_string()).filter(|value| !value.is_empty());
        if note.as_ref().is_some_and(|value| value.chars().count() > 2_000) {
            return Err(AppError::invalid_file_name("Catatan hasil sesi maksimal 2000 karakter."));
        }
        if state.session.as_ref().is_some_and(|session| !session.history_recorded && session.ended_at.is_none()) {
            let paused_duration = state.paused_duration
                + state.paused_at.map(|at| now - at).unwrap_or_else(Duration::zero);
            if let Some(session) = state.session.as_mut() {
                let elapsed = now - session.started_at - paused_duration;
                session.actual_duration_seconds = elapsed
                    .min(Duration::seconds(session.planned_duration_seconds as i64))
                    .num_seconds()
                    .max(0) as u64;
                session.outcome = Some(outcome);
                session.outcome_note = note;
                session.ended_at = Some(now);
            }
            // Persist the finalization decision before writing the event. A retry after a
            // crash reuses the same end date and outcome, including across UTC midnight.
            self.persist(&state)?;
        }
        if let Some(session) = state.session.as_ref().filter(|session| !session.history_recorded) {
            let event = SessionHistoryEvent {
                schema_version: 1,
                event_id: Uuid::new_v4(),
                session_id: session.session_id,
                task_id: session.task_id,
                task_title: session.task_title.clone(),
                mode: session.mode,
                status: session.outcome.unwrap_or(outcome),
                planned_duration_seconds: session.planned_duration_seconds,
                actual_duration_seconds: session.actual_duration_seconds,
                pause_count: session.pause_count,
                started_at: session.started_at,
                ended_at: session.ended_at.unwrap_or(now),
                outcome_note: session.outcome_note.clone(),
            };
            self.event_repository.append_session_event(&event)?;
            if let Some(session) = state.session.as_mut() {
                session.history_recorded = true;
            }
        }
        if state.session.is_some() {
            state.status = TimerStatus::Completed;
        }
        state.paused_at = None;
        self.persist(&state)?;
        Ok(Self::snapshot(&state, now))
    }

    pub fn reset(&self) -> Result<TimerSnapshot, AppError> {
        let mut state = self.lock_state()?;
        if state.session.as_ref().is_some_and(|session| !session.history_recorded) {
            return Err(AppError::invalid_file_name("Simpan hasil sesi timer sebelum reset."));
        }
        *state = TimerState::default();
        self.persist(&state)?;
        Ok(TimerSnapshot::default())
    }

    pub fn get_state(&self) -> TimerSnapshot {
        let now = Utc::now();
        let Ok(mut state) = self.state.lock() else { return TimerSnapshot::default() };
        Self::refresh_status(&mut state, now);
        Self::snapshot(&state, now)
    }

    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, TimerState>, AppError> {
        self.state.lock().map_err(|_| AppError::vault_not_accessible("Timer tidak dapat diakses."))
    }

    fn refresh_status(state: &mut TimerState, now: DateTime<Utc>) {
        if state.status == TimerStatus::Running
            && state.target_end_time.is_some_and(|target| target <= now)
        {
            state.status = TimerStatus::Completed;
        }
    }

    fn snapshot(state: &TimerState, now: DateTime<Utc>) -> TimerSnapshot {
        let remaining = match state.status {
            TimerStatus::Running => state.target_end_time.map(|target| (target - now).num_milliseconds().max(0) as u64).unwrap_or(0),
            TimerStatus::Paused => state.paused_remaining.num_milliseconds().max(0) as u64,
            _ => 0,
        };
        TimerSnapshot {
            mode: state.session.as_ref().map(|session| session.mode),
            status: state.status,
            remaining_seconds: remaining.div_ceil(1_000),
            planned_duration_seconds: state.session.as_ref().map(|session| session.planned_duration_seconds),
            session_id: state.session.as_ref().map(|session| session.session_id),
            task_id: state.session.as_ref().and_then(|session| session.task_id),
            task_title: state.session.as_ref().and_then(|session| session.task_title.clone()),
            started_at: state.session.as_ref().map(|session| session.started_at),
            pause_count: state.session.as_ref().map(|session| session.pause_count).unwrap_or(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::schema::VaultValidationRequest;
    use crate::repositories::event_repository::EventRepository;
    use crate::services::atomic_file_writer::PathLockRegistry;
    use crate::services::vault_setup_service::VaultSetupService;

    fn service() -> (tempfile::TempDir, tempfile::TempDir, TimerService) {
        let vault = tempfile::tempdir().unwrap();
        let app_data = tempfile::tempdir().unwrap();
        let setup = VaultSetupService::for_test(app_data.path());
        setup.setup(VaultValidationRequest { vault_path: vault.path().to_string_lossy().into_owned() }).unwrap();
        let repo = EventRepository::new(setup, Arc::new(PathLockRegistry::new()));
        let recovery = tempfile::tempdir().unwrap().keep();
        (vault, app_data, TimerService::new(repo, recovery))
    }

    #[test]
    fn timestamp_state_transitions_pause_resume_and_complete() {
        let (_vault, _app_data, timer) = service();
        let started = timer.start(TimerMode::Focus, 30, None, Some("Deep work".into())).unwrap();
        assert_eq!(started.status, TimerStatus::Running);
        assert_eq!(timer.pause().unwrap().status, TimerStatus::Paused);
        assert_eq!(timer.resume().unwrap().status, TimerStatus::Running);
        {
            let mut state = timer.state.lock().unwrap();
            state.target_end_time = Some(Utc::now() - Duration::seconds(1));
        }
        assert_eq!(timer.get_state().status, TimerStatus::Completed);
    }

    #[test]
    fn stop_appends_session_once_and_reset_clears_it() {
        let (vault, _app_data, timer) = service();
        let started = timer.start(TimerMode::Focus, 10, None, None).unwrap();
        timer.stop(SessionOutcome::Interrupted, Some("Phone call".into())).unwrap();
        timer.stop(SessionOutcome::Interrupted, Some("Phone call".into())).unwrap();
        let history = vault.path().join("NFDesk/.nfdesk/History");
        let contents = std::fs::read_dir(history)
            .unwrap()
            .flat_map(|year| std::fs::read_dir(year.unwrap().path()).unwrap())
            .flat_map(|month| std::fs::read_dir(month.unwrap().path()).unwrap())
            .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect::<String>();
        assert_eq!(contents.lines().count(), 1);
        assert_eq!(timer.get_state().session_id, Some(started.session_id.unwrap()));
        timer.reset().unwrap();
        assert_eq!(timer.get_state().status, TimerStatus::Idle);
    }
}
