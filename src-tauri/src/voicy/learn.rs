//! Learning from your corrections (layers 1–2 of the learning engine).
//!
//! After Voicy types, it watches only the text field it typed into, for a short
//! while, via the OS accessibility API (UI Automation on Windows, AX on macOS).
//! When you fix a word ("deepack" → "Deepak"), it learns a replacement; when
//! you habitually drop the final full stop in an app, it learns the tone; and
//! your edited text becomes a few-shot example for the AI cleanup.
//! Password fields are never read, and nothing is stored but the differences.

use log::{debug, info};
use serde::Serialize;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

use super::context::{self, ForegroundApp};
use super::{config, store};

const WATCH_FOR: Duration = Duration::from_secs(40);
const POLL_EVERY: Duration = Duration::from_millis(800);

// ---------------------------------------------------------------------------
// Pure diff logic (tested)
// ---------------------------------------------------------------------------

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Observation {
    /// (what was typed, what you changed it to)
    pub corrections: Vec<(String, String)>,
    pub removed_final_period: Option<bool>,
    pub lowered_start: Option<bool>,
    /// The dictation as you left it, when you edited it.
    pub edited: Option<String>,
}

/// Finds the dictated region in `final_text`, given the field right after the
/// paste (`baseline`). Returns None when the field changed in a way we can't
/// attribute (e.g. it was replaced wholesale).
pub fn edited_region(baseline: &str, pasted: &str, final_text: &str) -> Option<String> {
    let pasted = pasted.trim();
    let idx = baseline.rfind(pasted)?;
    let prefix = &baseline[..idx];
    let suffix = &baseline[idx + pasted.len()..];
    if !final_text.starts_with(prefix) {
        return None;
    }
    let rest = &final_text[prefix.len()..];
    let region = if !suffix.trim().is_empty() {
        rest.strip_suffix(suffix)?
    } else {
        rest
    };
    Some(region.trim().to_string())
}

fn tokens(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Word-level LCS alignment; returns blocks of (removed, inserted) words.
fn diff_blocks(a: &[String], b: &[String]) -> Vec<(Vec<String>, Vec<String>)> {
    let (n, m) = (a.len(), b.len());
    let mut dp = vec![vec![0u16; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            dp[i][j] = if a[i] == b[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut blocks = Vec::new();
    let (mut removed, mut inserted): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            if !removed.is_empty() || !inserted.is_empty() {
                blocks.push((std::mem::take(&mut removed), std::mem::take(&mut inserted)));
            }
            i += 1;
            j += 1;
        } else if j < m && (i == n || dp[i][j + 1] >= dp[i + 1][j]) {
            inserted.push(b[j].clone());
            j += 1;
        } else {
            removed.push(a[i].clone());
            i += 1;
        }
    }
    if !removed.is_empty() || !inserted.is_empty() {
        blocks.push((removed, inserted));
    }
    blocks
}

/// Whether "heard → written" looks like fixing a misheard word, not rewriting.
fn looks_like_a_fix(heard: &str, written: &str) -> bool {
    let h: String = heard
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    let w: String = written
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect();
    if h.is_empty() || w.is_empty() || written.chars().count() > 40 {
        return false;
    }
    if h == w {
        // Same letters: only a capitalization fix teaches something (a name).
        return heard != written && written.chars().next().is_some_and(char::is_uppercase);
    }
    strsim::normalized_damerau_levenshtein(&h, &w) > 0.6
        || (h.len() >= 4 && w.len() >= 4 && h[..2] == w[..2] && strsim::jaro_winkler(&h, &w) >= 0.8)
}

pub fn observe(pasted: &str, edited: &str) -> Observation {
    let mut obs = Observation::default();
    let pasted_t = pasted.trim();
    let edited_t = edited.trim();
    if edited_t.is_empty() || pasted_t == edited_t {
        // Untouched: that's a weak "it was right" for its style.
        if pasted_t == edited_t {
            obs.removed_final_period = pasted_t.ends_with('.').then_some(false);
            obs.lowered_start = pasted_t
                .chars()
                .next()
                .filter(|c| c.is_alphabetic())
                .map(|c| c.is_lowercase());
        }
        return obs;
    }

    let a = tokens(pasted_t);
    let b = tokens(edited_t);
    // A near-total rewrite isn't a correction to learn from.
    let shared = a.iter().filter(|w| b.contains(w)).count();
    if a.is_empty() || shared * 2 < a.len() {
        return obs;
    }
    for (removed, inserted) in diff_blocks(&a, &b) {
        if removed.is_empty() || inserted.is_empty() || removed.len() > 3 || inserted.len() > 3 {
            continue;
        }
        let heard = removed.join(" ");
        let written = inserted.join(" ");
        if looks_like_a_fix(&heard, &written) {
            obs.corrections.push((heard, written));
        }
    }

    if pasted_t.ends_with('.') && !pasted_t.ends_with("..") {
        obs.removed_final_period = Some(!edited_t.ends_with('.'));
    }
    let first = |s: &str| s.chars().find(|c| c.is_alphabetic());
    if let (Some(p), Some(e)) = (first(pasted_t), first(edited_t)) {
        if p.is_uppercase() && p.to_lowercase().eq(e.to_lowercase()) {
            obs.lowered_start = Some(e.is_lowercase());
        }
    }
    obs.edited = Some(edited_t.to_string());
    obs
}

// ---------------------------------------------------------------------------
// Reading the focused field
// ---------------------------------------------------------------------------

#[cfg(target_os = "windows")]
mod field {
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationTextPattern, IUIAutomationValuePattern,
        UIA_TextPatternId, UIA_ValuePatternId,
    };

    pub struct Reader {
        automation: IUIAutomation,
    }

    impl Reader {
        pub fn new() -> Option<Self> {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                    .ok()
                    .map(|automation| Self { automation })
            }
        }

        pub fn focused_text(&self) -> Option<String> {
            unsafe {
                let el = self.automation.GetFocusedElement().ok()?;
                if el.CurrentIsPassword().map(|b| b.as_bool()).unwrap_or(true) {
                    return None;
                }
                if let Ok(p) =
                    el.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                {
                    if let Ok(v) = p.CurrentValue() {
                        let s = v.to_string();
                        if !s.is_empty() {
                            return Some(s);
                        }
                    }
                }
                let tp = el
                    .GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                    .ok()?;
                let range = tp.DocumentRange().ok()?;
                range.GetText(20_000).ok().map(|b| b.to_string())
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod field {
    use std::ffi::{c_char, c_void, CString};

    type CFTypeRef = *const c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateSystemWide() -> CFTypeRef;
        fn AXUIElementCopyAttributeValue(
            el: CFTypeRef,
            attr: CFTypeRef,
            value: *mut CFTypeRef,
        ) -> i32;
    }
    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFStringCreateWithCString(alloc: CFTypeRef, s: *const c_char, enc: u32) -> CFTypeRef;
        fn CFRelease(cf: CFTypeRef);
        fn CFGetTypeID(cf: CFTypeRef) -> usize;
        fn CFStringGetTypeID() -> usize;
        fn CFStringGetLength(s: CFTypeRef) -> isize;
        fn CFStringGetMaximumSizeForEncoding(len: isize, enc: u32) -> isize;
        fn CFStringGetCString(s: CFTypeRef, buf: *mut c_char, size: isize, enc: u32) -> u8;
    }
    const UTF8: u32 = 0x0800_0100;

    unsafe fn cfstr(s: &str) -> CFTypeRef {
        let c = CString::new(s).expect("no NUL");
        CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), UTF8)
    }

    unsafe fn copy_attr(el: CFTypeRef, name: &str) -> Option<CFTypeRef> {
        let attr = cfstr(name);
        let mut value: CFTypeRef = std::ptr::null();
        let err = AXUIElementCopyAttributeValue(el, attr, &mut value);
        CFRelease(attr);
        (err == 0 && !value.is_null()).then_some(value)
    }

    unsafe fn to_string(s: CFTypeRef) -> Option<String> {
        if CFGetTypeID(s) != CFStringGetTypeID() {
            return None;
        }
        let len = CFStringGetLength(s);
        let size = CFStringGetMaximumSizeForEncoding(len, UTF8) + 1;
        let mut buf = vec![0 as c_char; size as usize];
        if CFStringGetCString(s, buf.as_mut_ptr(), size, UTF8) == 0 {
            return None;
        }
        let bytes: Vec<u8> = buf
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        String::from_utf8(bytes).ok()
    }

    pub struct Reader;

    impl Reader {
        pub fn new() -> Option<Self> {
            Some(Self)
        }

        pub fn focused_text(&self) -> Option<String> {
            unsafe {
                let system = AXUIElementCreateSystemWide();
                let focused = copy_attr(system, "AXFocusedUIElement");
                CFRelease(system);
                let focused = focused?;
                if let Some(role) = copy_attr(focused, "AXSubrole") {
                    let is_secure = to_string(role).as_deref() == Some("AXSecureTextField");
                    CFRelease(role);
                    if is_secure {
                        CFRelease(focused);
                        return None;
                    }
                }
                let value = copy_attr(focused, "AXValue");
                CFRelease(focused);
                let value = value?;
                let text = to_string(value);
                CFRelease(value);
                text
            }
        }
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod field {
    pub struct Reader;
    impl Reader {
        pub fn new() -> Option<Self> {
            None
        }
        pub fn focused_text(&self) -> Option<String> {
            None
        }
    }
}

// ---------------------------------------------------------------------------
// The watcher
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone)]
struct LearnedEvent {
    heard: String,
    written: String,
}

fn apply(app: &AppHandle, fg: &ForegroundApp, pasted: &str, obs: Observation) {
    let cfg = config::get(app);
    let key = fg.habit_key();
    if cfg.learn_habits {
        match obs.removed_final_period {
            Some(true) => store::bump_habit(app, &key, "removed_period"),
            Some(false) => store::bump_habit(app, &key, "kept_period"),
            None => {}
        }
        match obs.lowered_start {
            Some(true) => store::bump_habit(app, &key, "lowered_start"),
            Some(false) => store::bump_habit(app, &key, "kept_start"),
            None => {}
        }
    }
    for (heard, written) in &obs.corrections {
        store::bump(app, "corrections_seen", 1);
        let is_name = written.chars().next().is_some_and(char::is_uppercase)
            && heard.chars().next().is_some_and(char::is_lowercase);
        match store::observe_correction(app, heard, written, is_name) {
            Ok(true) => {
                info!("Learned a word from your correction");
                add_to_vocabulary(app, written);
                let _ = app.emit(
                    "voicy-learned",
                    LearnedEvent {
                        heard: heard.clone(),
                        written: written.clone(),
                    },
                );
            }
            Ok(false) => debug!("Correction noted; it activates if you make it again"),
            Err(e) => debug!("Couldn't store a correction: {e}"),
        }
    }
    if let Some(edited) = obs.edited {
        store::record_edit(app, pasted, &edited, &key);
    }
}

/// Adds a learned spelling to the speech model's vocabulary hint.
fn add_to_vocabulary(app: &AppHandle, word: &str) {
    let mut settings = crate::settings::get_settings(app);
    if settings
        .custom_words
        .iter()
        .any(|w| w.eq_ignore_ascii_case(word))
    {
        return;
    }
    settings.custom_words.push(word.to_string());
    crate::settings::write_settings(app, settings);
}

/// Password managers and similar: their fields are never read, even ones not
/// marked as password fields.
pub(crate) fn is_sensitive_app(fg: &ForegroundApp) -> bool {
    const SENSITIVE: &[&str] = &[
        "1password",
        "bitwarden",
        "keepass",
        "lastpass",
        "dashlane",
        "enpass",
        "keeper",
        "proton pass",
        "nordpass",
        "com.apple.keychainaccess",
        "credential",
        "password",
    ];
    let id = fg.id.to_lowercase();
    let title = fg.title.to_lowercase();
    SENSITIVE
        .iter()
        .any(|s| id.contains(s) || title.contains(s))
}

/// The text in the focused field right now (None for password fields or
/// when the app doesn't expose it).
pub(crate) fn read_focused_text() -> Option<String> {
    field::Reader::new()?.focused_text()
}

/// Starts watching the field Voicy just typed `pasted` into.
pub fn watch_after_paste(app: AppHandle, pasted: String) {
    if !config::get(&app).learning || pasted.trim().is_empty() {
        return;
    }
    let fg = context::foreground_app();
    // Never watch Voicy's own windows, or apps that hold secrets.
    if fg.id.contains("handy") || fg.id.contains("voicy") || is_sensitive_app(&fg) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("voicy-learn".into())
        .spawn(move || {
            let Some(reader) = field::Reader::new() else {
                return;
            };
            std::thread::sleep(Duration::from_millis(350));
            // Editors report line breaks as \r\n or \r; compare as \n.
            let read = || {
                reader
                    .focused_text()
                    .map(|t| t.replace("\r\n", "\n").replace('\r', "\n"))
            };
            let Some(baseline) = read() else {
                debug!("Learning: the focused field can't be read here");
                return;
            };
            if !baseline.contains(pasted.trim()) {
                debug!("Learning: the field doesn't show what was typed; skipping");
                return;
            }
            let started = Instant::now();
            let mut last = baseline.clone();
            while started.elapsed() < WATCH_FOR {
                std::thread::sleep(POLL_EVERY);
                if context::foreground_app().id != fg.id {
                    break;
                }
                match read() {
                    // Sent or cleared (chat apps): the last snapshot is the
                    // message as it went out.
                    Some(t) if t.trim().is_empty() => break,
                    Some(t) => last = t,
                    None => break,
                }
            }
            if let Some(region) = edited_region(&baseline, &pasted, &last) {
                let obs = observe(&pasted, &region);
                apply(&app, &fg, &pasted, obs);
            }
        });
    if let Err(e) = spawned {
        debug!("Couldn't start the learning watcher: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_dictated_region() {
        let baseline = "Hi team, Meet deepack at 5.";
        let final_text = "Hi team, Meet Deepak at 5";
        assert_eq!(
            edited_region(baseline, "Meet deepack at 5.", final_text).as_deref(),
            Some("Meet Deepak at 5")
        );
        // Text before the dictation was replaced: can't attribute.
        assert_eq!(edited_region(baseline, "Meet deepack at 5.", "Hello"), None);
    }

    #[test]
    fn learns_misheard_words_and_names() {
        let obs = observe(
            "Push it to get hub and ping deepak.",
            "Push it to GitHub and ping Deepak.",
        );
        assert!(obs
            .corrections
            .contains(&("get hub".into(), "GitHub".into())));
        assert!(obs
            .corrections
            .contains(&("deepak".into(), "Deepak".into())));
    }

    #[test]
    fn ignores_rewrites_and_learns_habits() {
        let obs = observe("Let's meet tomorrow.", "Actually can we do Friday instead");
        assert!(obs.corrections.is_empty());
        let obs = observe("Sounds good.", "sounds good");
        assert_eq!(obs.removed_final_period, Some(true));
        assert_eq!(obs.lowered_start, Some(true));
    }

    #[test]
    fn content_changes_are_not_learned_as_misheard() {
        // Swapping one word for an unrelated one is an edit, not a fix.
        let obs = observe("Meet me on Monday.", "Meet me on Friday.");
        assert!(obs.corrections.is_empty());
    }
}
