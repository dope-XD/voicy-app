//! Physical keyboard state helpers.

use std::time::{Duration, Instant};

/// Whether any of Ctrl / Alt(Option) / Shift / Win(Cmd) / Fn is physically held.
#[cfg(target_os = "windows")]
pub fn any_modifier_held() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .iter()
        // High bit set = key is down right now.
        .any(|vk| unsafe { GetAsyncKeyState(vk.0 as i32) } as u16 & 0x8000 != 0)
}

#[cfg(target_os = "macos")]
pub fn any_modifier_held() -> bool {
    use objc2_app_kit::{NSEvent, NSEventModifierFlags};
    let flags = NSEvent::modifierFlags_class();
    flags.intersects(
        NSEventModifierFlags::Control
            | NSEventModifierFlags::Option
            | NSEventModifierFlags::Shift
            | NSEventModifierFlags::Command
            | NSEventModifierFlags::Function,
    )
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub fn any_modifier_held() -> bool {
    false
}

/// Block until the user has let go of every modifier, or `timeout` passes.
///
/// A shortcut like Alt+Shift+Z that pastes must not inject Ctrl+V while Alt
/// and Shift are still down, or the target app receives Ctrl+Alt+Shift+V.
/// Returns whether the modifiers were released in time.
pub fn wait_for_modifiers_released(timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while any_modifier_held() {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}
