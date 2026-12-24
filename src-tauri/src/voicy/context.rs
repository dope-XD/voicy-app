//! Which app the text is going into, so Voicy can match its style.

use super::config::{EditLevel, EditLevels, Styles, Tone};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ForegroundApp {
    /// Lowercase executable name (Windows, e.g. "whatsapp.exe") or bundle id
    /// (macOS, e.g. "net.whatsapp.whatsapp").
    pub id: String,
    /// Window title, which tells browser tabs apart ("Inbox - Gmail").
    pub title: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppCategory {
    Personal,
    Work,
    Email,
    Code,
    Other,
}

impl ForegroundApp {
    /// A short stable key for per-app habits: the app, or the site for
    /// browsers ("chrome:web.whatsapp.com" is too precise to know, so the
    /// category of the tab title is used instead).
    pub fn habit_key(&self) -> String {
        let cat = self.category();
        if is_browser(&self.id) {
            format!("browser:{cat:?}").to_lowercase()
        } else {
            self.id.clone()
        }
    }

    pub fn category(&self) -> AppCategory {
        categorize(&self.id, &self.title)
    }
}

const PERSONAL: &[&str] = &[
    "whatsapp",
    "telegram",
    "signal",
    "messenger",
    "discord",
    "instagram",
    "imessage",
    "com.apple.messages",
    "facebook",
    "snapchat",
    "viber",
];
const WORK: &[&str] = &[
    "slack",
    "teams",
    "ms-teams",
    "google chat",
    "zoom",
    "webex",
    "mattermost",
    "lark",
];
const EMAIL: &[&str] = &[
    "outlook",
    "olk",
    "thunderbird",
    "com.apple.mail",
    "mailspring",
    "spark",
    "superhuman",
    "gmail",
    "proton mail",
];
const CODE: &[&str] = &[
    "code",
    "cursor",
    "windsurf",
    "devenv",
    "idea",
    "pycharm",
    "webstorm",
    "rider",
    "zed",
    "sublime",
    "com.microsoft.vscode",
    "terminal",
    "windowsterminal",
    "iterm",
    "warp",
    "kiro",
    "antigravity",
];
/// Browser executables (matched on the name without ".exe") and bundle ids
/// (matched as a prefix).
const BROWSERS: &[&str] = &[
    "chrome",
    "msedge",
    "firefox",
    "brave",
    "opera",
    "arc",
    "vivaldi",
    "comet",
    "safari",
    "com.google.chrome",
    "com.apple.safari",
    "company.thebrowser",
    "org.mozilla.firefox",
    "com.microsoft.edgemac",
    "com.brave.browser",
];

fn is_browser(id: &str) -> bool {
    let stem = id.trim_end_matches(".exe");
    BROWSERS
        .iter()
        .any(|b| stem == *b || (b.contains('.') && id.starts_with(b)))
}

fn matches_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

pub fn categorize(id: &str, title: &str) -> AppCategory {
    let id = id.to_lowercase();
    let title = title.to_lowercase();
    // In a browser the tab title is what tells us where we are.
    let hay = if is_browser(&id) {
        title.as_str()
    } else {
        id.as_str()
    };
    if matches_any(hay, EMAIL) {
        AppCategory::Email
    } else if matches_any(hay, PERSONAL) {
        AppCategory::Personal
    } else if matches_any(hay, WORK) {
        AppCategory::Work
    } else if !is_browser(&id) && matches_any(&id, CODE) {
        AppCategory::Code
    } else {
        AppCategory::Other
    }
}

pub fn edit_level_for(levels: &EditLevels, category: AppCategory) -> EditLevel {
    match category {
        AppCategory::Personal => levels.personal,
        AppCategory::Work => levels.work,
        AppCategory::Email => levels.email,
        AppCategory::Code => levels.code,
        AppCategory::Other => levels.other,
    }
}

pub fn tone_for(styles: &Styles, category: AppCategory) -> Tone {
    match category {
        AppCategory::Personal => styles.personal,
        AppCategory::Work => styles.work,
        AppCategory::Email => styles.email,
        // Code editors get exact text: no chat-style changes.
        AppCategory::Code => Tone::Formal,
        AppCategory::Other => styles.other,
    }
}

#[cfg(target_os = "windows")]
pub fn foreground_app() -> ForegroundApp {
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, HWND};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            return ForegroundApp::default();
        }
        let mut title_buf = [0u16; 512];
        let len = GetWindowTextW(hwnd, &mut title_buf);
        let title = String::from_utf16_lossy(&title_buf[..len.max(0) as usize]);

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut id = String::new();
        if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut buf = [0u16; 1024];
            let mut size = buf.len() as u32;
            if QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            )
            .is_ok()
            {
                let path = String::from_utf16_lossy(&buf[..size as usize]);
                id = path
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or_default()
                    .to_lowercase();
            }
            let _ = CloseHandle(handle);
        }
        ForegroundApp { id, title }
    }
}

#[cfg(target_os = "macos")]
pub fn foreground_app() -> ForegroundApp {
    use objc2_app_kit::NSWorkspace;
    let workspace = NSWorkspace::sharedWorkspace();
    let Some(app) = workspace.frontmostApplication() else {
        return ForegroundApp::default();
    };
    let id = app
        .bundleIdentifier()
        .map(|s| s.to_string().to_lowercase())
        .unwrap_or_default();
    let title = app
        .localizedName()
        .map(|s| s.to_string())
        .unwrap_or_default();
    ForegroundApp { id, title }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn foreground_app() -> ForegroundApp {
    ForegroundApp::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_apps() {
        assert_eq!(categorize("whatsapp.exe", ""), AppCategory::Personal);
        assert_eq!(categorize("slack.exe", ""), AppCategory::Work);
        assert_eq!(categorize("olk.exe", ""), AppCategory::Email);
        assert_eq!(categorize("code.exe", ""), AppCategory::Code);
        assert_eq!(categorize("notepad.exe", ""), AppCategory::Other);
    }

    #[test]
    fn browser_tabs_use_the_title() {
        assert_eq!(
            categorize("chrome.exe", "Inbox (3) - Gmail"),
            AppCategory::Email
        );
        assert_eq!(categorize("msedge.exe", "WhatsApp"), AppCategory::Personal);
        assert_eq!(categorize("chrome.exe", "Rust docs"), AppCategory::Other);
        // Not browsers, despite containing browser names.
        assert_eq!(categorize("searchhost.exe", "WhatsApp"), AppCategory::Other);
    }
}
