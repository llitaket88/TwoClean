use futures::AsyncReadExt;
use gpui_kit::http_client::{AsyncBody, HttpClient, HttpRequestExt, RedirectPolicy, Request};
use std::sync::Arc;
use std::time::Duration;

use sysinfo::{Pid, ProcessesToUpdate, System};
use walkdir::WalkDir;
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE},
        System::Threading::CreateMutexW,
        UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW},
    },
    core::PCWSTR,
};

/// Рекурсивно вычисляет размер директории в байтах.
pub fn get_dir_size(path: &std::path::Path) -> u64 {
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

/// Форматирует размер в байтах в читаемую строку.
pub fn format_size(bytes: u64) -> String {
    const GB: u64 = 1_073_741_824;
    const MB: u64 = 1_048_576;
    const KB: u64 = 1_024;

    if bytes >= GB {
        format!("{:.1} ГБ", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} МБ", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} КБ", bytes as f64 / KB as f64)
    } else {
        format!("{} Б", bytes)
    }
}

pub struct SingleInstance {
    handle: HANDLE,
}

impl SingleInstance {
    pub fn new(name: &str) -> Option<Self> {
        let name: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let handle = unsafe { CreateMutexW(None, false, PCWSTR(name.as_ptr())) }.ok()?;
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                let _ = CloseHandle(handle);
            }
            return None;
        }
        Some(Self { handle })
    }
}

impl Drop for SingleInstance {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.handle);
        }
    }
}

/// Отображает сообщение о запущенном приложении
pub fn show_already_running_message() {
    let title: Vec<u16> = "Внимание\0".encode_utf16().collect();
    let message: Vec<u16> = "Приложение уже запущено!\0".encode_utf16().collect();
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(message.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

/// Проверка запущенных процессов 1С в текущей сессии
pub fn has_running_1c_processes() -> bool {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, true);

    let current_pid = Pid::from_u32(std::process::id());

    let current_session_id = match system.process(current_pid) {
        Some(process) => process.session_id(),
        None => return false,
    };

    system.processes().values().any(|process| {
        let is_same_session = process.session_id() == current_session_id;

        if is_same_session {
            let name = process.name().to_string_lossy().to_ascii_lowercase();
            name.starts_with("1cv8") && name.ends_with(".exe")
        } else {
            false
        }
    })
}

const GITHUB_API_URL: &str = "https://api.github.com";
const GITHUB_RELEASE_REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Получает данные о новой версии программы с GitHub
pub async fn get_data_from_github(http_client: Arc<dyn HttpClient>) -> Option<String> {
    match latest_github_release("llitaket88/TwoClean", false, http_client).await {
        Ok(tag_name) => Some(tag_name.trim_start_matches('v').to_string()),
        Err(_e) => None,
    }
}

async fn latest_github_release(
    repo_name_with_owner: &str,
    pre_release: bool,
    http_client: Arc<dyn HttpClient>,
) -> anyhow::Result<String> {
    let url = format!("{GITHUB_API_URL}/repos/{repo_name_with_owner}/releases");
    let request = Request::get(url)
        .follow_redirects(RedirectPolicy::FollowAll)
        .timeout(GITHUB_RELEASE_REQUEST_TIMEOUT)
        .body(AsyncBody::default())?;

    let mut response = http_client.send(request).await?;
    let mut body = Vec::new();
    response.body_mut().read_to_end(&mut body).await?;

    if response.status().is_client_error() {
        let text = String::from_utf8_lossy(&body);
        anyhow::bail!(
            "status error {}, response: {text:?}",
            response.status().as_u16()
        );
    }

    let releases: Vec<serde_json::Value> = serde_json::from_slice(&body)?;
    releases
        .into_iter()
        .find(|release| release["prerelease"].as_bool().unwrap_or(false) == pre_release)
        .and_then(|release| release["tag_name"].as_str().map(str::to_owned))
        .ok_or_else(|| anyhow::anyhow!("no matching release found"))
}
