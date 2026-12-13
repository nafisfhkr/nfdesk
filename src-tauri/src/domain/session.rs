use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimerMode {
    Focus,
    ShortBreak,
    LongBreak,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimerStatus {
    Idle,
    Running,
    Paused,
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionOutcome {
    Completed,
    Interrupted,
    Abandoned,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FocusSession {
    pub session_id: Uuid,
    pub task_id: Option<Uuid>,
    pub task_title: Option<String>,
    pub mode: TimerMode,
    pub planned_duration_seconds: u64,
    pub started_at: DateTime<Utc>,
    pub pause_count: u32,
    pub actual_duration_seconds: u64,
    pub history_recorded: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerSnapshot {
    pub mode: Option<TimerMode>,
    pub status: TimerStatus,
    pub remaining_seconds: u64,
    pub planned_duration_seconds: Option<u64>,
    pub session_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub task_title: Option<String>,
    pub started_at: Option<DateTime<Utc>>,
    pub pause_count: u32,
}

impl Default for TimerSnapshot {
    fn default() -> Self {
        Self {
            mode: None,
            status: TimerStatus::Idle,
            remaining_seconds: 0,
            planned_duration_seconds: None,
            session_id: None,
            task_id: None,
            task_title: None,
            started_at: None,
            pause_count: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHistoryEvent {
    pub schema_version: u32,
    pub event_id: Uuid,
    pub session_id: Uuid,
    pub task_id: Option<Uuid>,
    pub task_title: Option<String>,
    pub mode: TimerMode,
    pub status: SessionOutcome,
    pub planned_duration_seconds: u64,
    pub actual_duration_seconds: u64,
    pub pause_count: u32,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    pub outcome_note: Option<String>,
}
