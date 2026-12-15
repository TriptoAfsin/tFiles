//! Win+E for the default file manager (issue 44).
//!
//! Windows 11 26H2 and 25H2 are given a new Win+E path that starts File Explorer directly, without the registry key the
//! default-file-manager setting writes (Directory Opus has the same trouble; their forum names a feature flag, 63202390). Catching
//! the chord with the keyboard layer still works, as long as a rustyfiles process runs. This is what is left of the old shell's
//! keyboard layer: it takes Win+E and nothing else (no Windows-key taps, no Alt+Tab), and only while rustyfiles is the default
//! file manager.

use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use gpui_kit::*;
use rf_win::winkey::{Beat, Combo, Deliver, HEARTBEAT_EVERY_MS, KeyService, Posted};
use rf_win::switcher::hook::LowLevelHook;

use crate::settings::Settings;

/// For tests of the layer from outside: decisions are logged, no key is swallowed or sent, nothing is opened.
const ENV_LOG_ONLY: &str = "RUSTYFILES_KEYS_LOG_ONLY";

struct KeysHost {
    service: KeyService<LowLevelHook>,
    log_only: bool,
    // (kept alive: dropping a task stops it)
    _beat: Task<()>,
    _posts: Task<()>,
}

impl Global for KeysHost {}

/// Takes Win+E while rustyfiles is the default file manager, and looks again every few seconds (the Settings switch writes the
/// registry, not the settings file). Not for test copies.
pub fn watch(cx: &mut App) {
    apply(cx);
    cx.spawn(async move |cx| {
        let mut last = None;
        loop {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            let now = cx.update(|_| rf_win::default_fm::is_enabled(rf_win::default_fm::CLASSES));
            if last.is_some_and(|l| l != now) {
                cx.update(apply);
            }
            last = Some(now);
        }
    })
    .detach();
}

fn apply(cx: &mut App) {
    if !rf_win::default_fm::is_enabled(rf_win::default_fm::CLASSES) {
        stop(cx);
        return;
    }
    if !cx.has_global::<KeysHost>() {
        start(cx);
    }
    let host = cx.global_mut::<KeysHost>();
    host.service.set_combos(false);
    host.service.set_digits(false);
    host.service.set_search(false);
    host.service.set_win_e(true);
    match host.service.set_wanted(false, false) {
        Ok(()) => log::info!("keys: ready - Win+E opens rustyfiles (the default file manager)"),
        Err(e) => log::warn!("keys: the keyboard layer could not start: {e:#}"),
    }
}

/// Removes the hook and everything that served it. Safe to call at any time.
fn stop(cx: &mut App) {
    if !cx.has_global::<KeysHost>() {
        return;
    }
    let mut host = cx.remove_global::<KeysHost>();
    host.service.stop_because("rustyfiles is not the default file manager");
}

fn start(cx: &mut App) {
    let log_only = std::env::var(ENV_LOG_ONLY).ok().is_some_and(|v| v == "1");
    let (tx, mut rx) = futures::channel::mpsc::unbounded::<Posted>();
    let deliver: Deliver = Arc::new(move |p| {
        let _ = tx.unbounded_send(p);
    });
    let service = KeyService::system(deliver, log_only);
    let posts = cx.spawn(async move |cx| {
        while let Some(p) = rx.next().await {
            cx.update(|cx| on_posted(p, cx));
        }
    });
    let beat = cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_millis(HEARTBEAT_EVERY_MS)).await;
            if !cx.update(beat_once) {
                break;
            }
        }
    });
    cx.set_global(KeysHost { service, log_only, _beat: beat, _posts: posts });
}

/// One beat: proves this thread is alive to the hook and lets the service look at the hook. False when the layer is gone.
fn beat_once(cx: &mut App) -> bool {
    if !cx.has_global::<KeysHost>() {
        return false;
    }
    if matches!(cx.global_mut::<KeysHost>().service.heartbeat(false), Beat::GaveUp) {
        log::debug!("keys: the layer has given up");
    }
    true
}

fn on_posted(p: Posted, cx: &mut App) {
    let Some(log_only) = cx.try_global::<KeysHost>().map(|h| h.log_only) else { return };
    if !matches!(p, Posted::WinCombo(Combo::Explorer)) {
        return;
    }
    if log_only {
        log::info!("win+e: would open a file window (log only)");
        return;
    }
    open_files_window(cx);
    log::info!("win+e: opened a file window");
}

fn open_files_window(cx: &mut App) {
    // With Settings > "Open folders from other programs in a new window" off, a window that is open takes it as a tab: the same way
    // in as a second launch, so the setting holds whichever process caught the key (it was a new window every time here).
    let prefs = cx.global::<Settings>();
    if !prefs.launch_in_new_window || (crate::workspace::can_restore_win_e_session(prefs) && !crate::workspace::has_browser_window(cx)) {
        crate::workspace::route_ipc_shown(crate::workspace::WIN_E_ARG.to_string(), cx);
        return;
    }
    // (in front: this program is not the one in front when the key comes, issue 367)
    if let Some(rf_win::switcher::activate::Outcome::Flashed) = crate::open_main_window_in_front(None, cx) {
        log::info!("win+e: Windows would not let the new window come to the front; its taskbar button flashes");
    }
}
