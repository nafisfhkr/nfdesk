use chrono::{Datelike, Utc};
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::sync::Arc;

use crate::domain::session::{SessionHistoryEvent, TaskFocusMetrics, TimerMode};
use crate::errors::AppError;
use crate::services::atomic_file_writer::PathLockRegistry;
use crate::services::vault_setup_service::VaultSetupService;

#[derive(Clone)]
pub struct EventRepository {
    vault_setup_service: VaultSetupService,
    lock_registry: Arc<PathLockRegistry>,
}

impl EventRepository {
    pub fn new(
        vault_setup_service: VaultSetupService,
        lock_registry: Arc<PathLockRegistry>,
    ) -> Self {
        Self { vault_setup_service, lock_registry }
    }

    pub fn append_session_event(&self, event: &SessionHistoryEvent) -> Result<(), AppError> {
        let date = event.ended_at.date_naive();
        let layout = self.vault_setup_service.load_active_layout()?;
        let parent = layout.ensure_history_month_directory(date)?;
        let relative_parent = format!(
            "NFDesk/{}/{:04}/{:02}",
            layout.manifest().history_directory,
            date.year(),
            date.month()
        );
        let file_name = format!("{}.jsonl", date.format("%Y-%m-%d"));
        let path = layout.guard().resolve_safe_file(
            Path::new(&relative_parent),
            &file_name,
            &["jsonl"],
        )?;

        self.lock_registry.with_lock(&path, || {
            if path.exists() {
                let file = fs::File::open(&path).map_err(|_| {
                    AppError::vault_not_accessible("Tidak dapat membaca riwayat fokus.")
                })?;
                for line in BufReader::new(file).lines() {
                    let line = line.map_err(|_| {
                        AppError::vault_not_accessible("Tidak dapat membaca riwayat fokus.")
                    })?;
                    if let Ok(existing) = serde_json::from_str::<SessionHistoryEvent>(&line) {
                        if existing.session_id == event.session_id {
                            return Ok(());
                        }
                    }
                }
            }

            let serialized = serde_json::to_vec(event).map_err(|_| {
                AppError::vault_not_accessible("Tidak dapat menyiapkan event riwayat fokus.")
            })?;
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|_| AppError::vault_not_accessible("Tidak dapat menulis riwayat fokus."))?;
            file.write_all(&serialized)
                .and_then(|_| file.write_all(b"\n"))
                .and_then(|_| file.sync_data())
                .map_err(|_| AppError::vault_not_accessible("Tidak dapat menyimpan riwayat fokus."))
        })?;
        let _ = parent;
        Ok(())
    }

    pub fn task_focus_metrics(&self, task_id: uuid::Uuid) -> Result<TaskFocusMetrics, AppError> {
        let layout = self.vault_setup_service.load_active_layout()?;
        let history_root = layout.guard().resolve_relative(Path::new(&format!("NFDesk/{}", layout.manifest().history_directory)))?;
        let mut metrics = TaskFocusMetrics::default();
        let Ok(years) = fs::read_dir(history_root) else { return Ok(metrics) };
        for year in years.flatten() {
            if !year.file_type().is_ok_and(|kind| kind.is_dir()) || !year.file_name().to_string_lossy().chars().all(|c| c.is_ascii_digit()) { continue; }
            let Ok(months) = fs::read_dir(year.path()) else { continue };
            for month in months.flatten() {
                if !month.file_type().is_ok_and(|kind| kind.is_dir()) || !month.file_name().to_string_lossy().chars().all(|c| c.is_ascii_digit()) { continue; }
                let Ok(files) = fs::read_dir(month.path()) else { continue };
                for file in files.flatten() {
                    if !file.file_type().is_ok_and(|kind| kind.is_file()) || file.path().extension().map(|extension| extension != "jsonl").unwrap_or(true) { continue; }
                    let relative = file.path().strip_prefix(layout.guard().vault_root()).map_err(|_| AppError::path_outside_vault("Path riwayat di luar Vault."))?.to_path_buf();
                    let relative_parent = relative.parent().unwrap_or(Path::new(""));
                    let file_name = file.file_name();
                    let safe_path = layout.guard().resolve_safe_file(relative_parent, &file_name.to_string_lossy(), &["jsonl"])?;
                    let Ok(input) = fs::File::open(safe_path) else { continue; };
                    for line in BufReader::new(input).lines().flatten() {
                        let Ok(event) = serde_json::from_str::<SessionHistoryEvent>(&line) else { continue };
                        if event.schema_version == 1 && event.task_id == Some(task_id) && event.mode == TimerMode::Focus {
                            metrics.actual_sessions += 1;
                            metrics.focused_minutes += event.actual_duration_seconds / 60;
                        }
                    }
                }
            }
        }
        Ok(metrics)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::schema::VaultValidationRequest;
    use crate::domain::session::{SessionOutcome, TimerMode};
    use crate::services::atomic_file_writer::PathLockRegistry;
    use crate::services::vault_setup_service::VaultSetupService;
    use std::sync::Arc;
    use uuid::Uuid;

    fn setup() -> (tempfile::TempDir, tempfile::TempDir, EventRepository) {
        let vault = tempfile::tempdir().unwrap();
        let app_data = tempfile::tempdir().unwrap();
        let service = VaultSetupService::for_test(app_data.path());
        service.setup(VaultValidationRequest {
            vault_path: vault.path().to_string_lossy().into_owned(),
        }).unwrap();
        let repo = EventRepository::new(service, Arc::new(PathLockRegistry::new()));
        (vault, app_data, repo)
    }

    fn event(session_id: Uuid) -> SessionHistoryEvent {
        let now = Utc::now();
        SessionHistoryEvent {
            schema_version: 1,
            event_id: Uuid::new_v4(),
            session_id,
            task_id: None,
            task_title: None,
            mode: TimerMode::Focus,
            status: SessionOutcome::Completed,
            planned_duration_seconds: 60,
            actual_duration_seconds: 60,
            pause_count: 0,
            started_at: now - chrono::Duration::seconds(60),
            ended_at: now,
            outcome_note: None,
        }
    }

    #[test]
    fn appends_valid_jsonl_in_guarded_history_directory() {
        let (vault, _app_data, repo) = setup();
        let record = event(Uuid::new_v4());
        repo.append_session_event(&record).unwrap();
        let path = vault.path().join(format!(
            "NFDesk/.nfdesk/History/{:04}/{:02}/{}.jsonl",
            record.ended_at.year(), record.ended_at.month(), record.ended_at.format("%Y-%m-%d")
        ));
        let line = fs::read_to_string(path).unwrap();
        let decoded: SessionHistoryEvent = serde_json::from_str(line.trim()).unwrap();
        assert_eq!(decoded, record);
    }

    #[test]
    fn repeated_session_append_is_idempotent() {
        let (vault, _app_data, repo) = setup();
        let record = event(Uuid::new_v4());
        repo.append_session_event(&record).unwrap();
        repo.append_session_event(&record).unwrap();
        let path = vault.path().join(format!(
            "NFDesk/.nfdesk/History/{:04}/{:02}/{}.jsonl",
            record.ended_at.year(), record.ended_at.month(), record.ended_at.format("%Y-%m-%d")
        ));
        assert_eq!(fs::read_to_string(path).unwrap().lines().count(), 1);
    }
}
