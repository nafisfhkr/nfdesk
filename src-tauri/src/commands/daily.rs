use chrono::{Local, NaiveDate};
use std::fs;
use std::path::Path;
use tauri::State;

use crate::errors::AppError;
use crate::services::vault_setup_service::VaultSetupService;
use crate::services::atomic_file_writer::AtomicFileWriter;

#[tauri::command]
pub fn daily_append_page(
    page: String,
    content: String,
    date: Option<String>,
    service: State<'_, VaultSetupService>,
) -> Result<(), AppError> {
    let page = match page.as_str() {
        "Daily" | "Journal" | "Manifesting" | "Reflection" => page,
        _ => return Err(AppError::invalid_file_name("Halaman daily tidak dikenal.")),
    };
    let date = match date {
        Some(value) => NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::invalid_file_name("Format tanggal tidak valid."))?,
        None => Local::now().date_naive(),
    };
    let layout = service.load_active_layout()?;
    let dir = layout.ensure_daily_date_directories(date)?;
    let relative = dir.strip_prefix(layout.guard().vault_root())
        .map_err(|_| AppError::path_outside_vault("Path daily di luar Vault."))?;
    let filename = if page == "Daily" {
        format!("{} Daily.md", date.format("%Y-%m-%d"))
    } else {
        format!("{page}.md")
    };
    let path = layout.guard().resolve_safe_file(relative, &filename, &["md"])?;
    let heading = format!("## {page}");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let addition = content.trim();
    if addition.is_empty() { return Ok(()); }
    let mut lines: Vec<String> = existing.lines().map(str::to_string).collect();
    if let Some(start) = lines.iter().position(|line| line.trim() == heading) {
        let end = lines.iter().enumerate().skip(start + 1)
            .find(|(_, line)| line.starts_with("# ") || line.starts_with("## "))
            .map(|(index, _)| index).unwrap_or(lines.len());
        lines.insert(end, addition.to_string());
    } else {
        if !lines.is_empty() && !lines.last().is_some_and(|line| line.is_empty()) { lines.push(String::new()); }
        if !lines.is_empty() { lines.push(String::new()); }
        lines.push(heading);
        lines.push(String::new());
        lines.push(addition.to_string());
    }
    let next = format!("{}\n", lines.join("\n"));
    AtomicFileWriter::new().replace(Path::new(&path), next.as_bytes())
}
