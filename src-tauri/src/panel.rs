//! Windows: the notification-area icon and the panel it opens on right-click.
//!
//! Slint's own tray icon can only open a native Windows menu, which cannot be
//! styled. This icon reports the button and the cursor instead, so a right-click
//! opens a Slint panel drawn like the settings window. The panel exists only
//! while it is open.

use crate::{view, Fact, Limit, Theme, TrayPanel};
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{E_INVALIDARG, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateIcon, CreateWindowExW, DefWindowProcW, DestroyIcon, DestroyWindow,
    FindWindowW, GetCursorPos, GetWindowRect, IsWindowVisible, RegisterClassW,
    RegisterWindowMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HC_ACTION, HHOOK,
    MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_LBUTTONUP, WM_MBUTTONUP,
    WM_RBUTTONUP, WM_XBUTTONUP, WNDCLASSW, WS_EX_TOOLWINDOW, WS_POPUP,
};

const WM_TRAY: u32 = WM_APP + 7;
/// Logical width of the panel; its height follows the content.
const PANEL_WIDTH: f32 = 320.0;

struct Icon {
    hwnd: HWND,
    data: NOTIFYICONDATAW,
}

/// Content height, then the work area, scale and taskbar edge of the monitor.
type Placement = (f32, (i32, i32, i32, i32), f32, u32);

struct Panel {
    window: TrayPanel,
    /// Where the right-click happened, in physical screen pixels.
    cursor: (i32, i32),
    /// The hidden-icons flyout the click came from, which the panel must not cover.
    flyout: Option<(i32, i32, i32, i32)>,
    /// What the window was last placed for.
    placed: Option<Placement>,
    shown: Option<view::PanelView>,
    _tick: slint::Timer,
    _click_away: Option<ClickAway>,
}

/// Closes the panel on a click anywhere else on the desktop, for as long as it
/// lives. The lost-focus event alone is not enough: Windows often refuses the
/// foreground to a tray-only process, and a window that never had the focus is
/// never told it lost it.
struct ClickAway(HHOOK);

impl ClickAway {
    fn install() -> Option<Self> {
        unsafe {
            let instance = GetModuleHandleW(None).ok()?;
            SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), Some(instance.into()), 0)
                .ok()
                .map(Self)
        }
    }
}

impl Drop for ClickAway {
    fn drop(&mut self) {
        let _ = unsafe { UnhookWindowsHookEx(self.0) };
    }
}

/// Sees every mouse event on the desktop while the panel is open, on the
/// event-loop thread. It must return at once: Windows drops a slow hook.
unsafe extern "system" fn mouse_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // On release, like the tray icon's own messages: a click on the icon then
    // closes the panel whichever of the two arrives first, however long it lasts.
    let released = matches!(
        wparam.0 as u32,
        WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP
    );
    if code == HC_ACTION as i32 && released {
        let point = unsafe { (*(lparam.0 as *const MSLLHOOKSTRUCT)).pt };
        if !rect_contains(PANEL_RECT.get(), (point.x, point.y)) {
            let _ = slint::invoke_from_event_loop(close);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn rect_contains(rect: (i32, i32, i32, i32), point: (i32, i32)) -> bool {
    (rect.0..rect.2).contains(&point.0) && (rect.1..rect.3).contains(&point.1)
}

thread_local! {
    // All of this lives on the event-loop thread, which also runs the icon's window procedure.
    static ICON: RefCell<Option<Icon>> = const { RefCell::new(None) };
    static PANEL: RefCell<Option<Panel>> = const { RefCell::new(None) };
    /// Set while the panel window is created, for the window attributes hook.
    static CREATING_PANEL: Cell<bool> = const { Cell::new(false) };
    static CLOSED_AT: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The open panel on screen (left, top, right, bottom), in physical pixels.
    static PANEL_RECT: Cell<(i32, i32, i32, i32)> = const { Cell::new((0, 0, 0, 0)) };
}

/// Selects Slint's backend with a hook that makes the panel a borderless,
/// always-on-top tool window with rounded corners and no taskbar button.
pub(crate) fn select_backend() -> Result<(), slint::PlatformError> {
    use winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(|attributes| {
            if !CREATING_PANEL.get() {
                return attributes;
            }
            attributes
                .with_decorations(false)
                .with_resizable(false)
                .with_window_level(winit::window::WindowLevel::AlwaysOnTop)
                .with_skip_taskbar(true)
                .with_undecorated_shadow(true)
                .with_corner_preference(CornerPreference::Round)
        })
        .select()
}

/// The tray picture as RGBA pixels, width and height.
pub(crate) fn tray_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(include_bytes!("../ui/tray.png")));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    pixels.truncate(info.buffer_size());
    (info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight).then_some((
        pixels,
        info.width,
        info.height,
    ))
}

pub(crate) fn add_icon(
    rgba: &[u8],
    width: u32,
    height: u32,
    tip: &str,
) -> windows::core::Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance.into(),
            lpszClassName: w!("CodexRpcTray"),
            ..Default::default()
        };
        RegisterClassW(&class);
        let icon = icon_handle(rgba, width, height)?;
        // Never shown, but top-level: a message-only window would miss the
        // "TaskbarCreated" broadcast.
        let hwnd = match CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("CodexRpcTray"),
            PCWSTR::null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance.into()),
            None,
        ) {
            Ok(hwnd) => hwnd,
            Err(error) => {
                let _ = DestroyIcon(icon);
                return Err(error);
            }
        };
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: WM_TRAY,
            hIcon: icon,
            ..Default::default()
        };
        write_tip(&mut data, tip);
        if let Err(error) = Shell_NotifyIconW(NIM_ADD, &data).ok() {
            let _ = DestroyWindow(hwnd);
            let _ = DestroyIcon(icon);
            return Err(error);
        }
        ICON.with(|slot| *slot.borrow_mut() = Some(Icon { hwnd, data }));
    }
    Ok(())
}

pub(crate) fn set_icon(rgba: &[u8], width: u32, height: u32) {
    let Ok(handle) = icon_handle(rgba, width, height) else {
        return;
    };
    // The shell can call `window_proc` back, which reads ICON: never borrow it across a shell call.
    let changed = ICON.with(|slot| {
        slot.borrow_mut().as_mut().map(|icon| {
            let old = std::mem::replace(&mut icon.data.hIcon, handle);
            (icon.data, old)
        })
    });
    unsafe {
        let unused = match changed {
            Some((data, old)) => {
                let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
                old
            }
            None => handle,
        };
        let _ = DestroyIcon(unused);
    }
}

pub(crate) fn set_tip(tip: &str) {
    let changed = ICON.with(|slot| {
        slot.borrow_mut().as_mut().map(|icon| {
            write_tip(&mut icon.data, tip);
            icon.data
        })
    });
    if let Some(data) = changed {
        let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
    }
}

pub(crate) fn shutdown() {
    if let Some(panel) = PANEL.with(|slot| slot.borrow_mut().take()) {
        let _ = panel.window.hide();
    }
    if let Some(icon) = ICON.with(|slot| slot.borrow_mut().take()) {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &icon.data);
            let _ = DestroyIcon(icon.data.hIcon);
            let _ = DestroyWindow(icon.hwnd);
        }
    }
}

fn write_tip(data: &mut NOTIFYICONDATAW, tip: &str) {
    data.szTip = [0; 128];
    for (slot, unit) in data.szTip.iter_mut().zip(tip.encode_utf16().take(127)) {
        *slot = unit;
    }
}

fn icon_handle(
    rgba: &[u8],
    width: u32,
    height: u32,
) -> windows::core::Result<windows::Win32::UI::WindowsAndMessaging::HICON> {
    let bytes = (width as usize)
        .checked_mul(height as usize)
        .and_then(|pixels| pixels.checked_mul(4));
    // CreateIcon reads as many bytes as the size announces.
    let (Ok(columns @ 1..), Ok(rows @ 1..), true) = (
        i32::try_from(width),
        i32::try_from(height),
        bytes == Some(rgba.len()),
    ) else {
        return Err(E_INVALIDARG.into());
    };
    let bgra: Vec<u8> = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|px| [px[2], px[1], px[0], px[3]])
        .collect();
    // The alpha channel draws the shape; the AND mask (1 bit per pixel, rows padded to 16 bits) stays clear.
    let mask = vec![0u8; width.div_ceil(16) as usize * 2 * height as usize];
    unsafe { CreateIcon(None, columns, rows, 1, 32, mask.as_ptr(), bgra.as_ptr()) }
}

fn taskbar_created() -> u32 {
    static ID: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ID.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_TRAY {
        // Slint work runs from its own event-loop turn, not inside this window procedure.
        match lparam.0 as u32 & 0xFFFF {
            WM_LBUTTONUP => {
                let _ = slint::invoke_from_event_loop(crate::open_settings);
            }
            WM_RBUTTONUP | WM_CONTEXTMENU => {
                let mut cursor = POINT::default();
                let _ = unsafe { GetCursorPos(&mut cursor) };
                let _ = slint::invoke_from_event_loop(move || toggle((cursor.x, cursor.y)));
            }
            _ => {}
        }
        return LRESULT(0);
    }
    // 0 means the message could not be registered; it is also WM_NULL.
    if msg != 0 && msg == taskbar_created() {
        // Explorer restarted and forgot the icon.
        if let Some(data) = ICON.with(|slot| slot.borrow().as_ref().map(|icon| icon.data)) {
            let _ = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
        }
        return LRESULT(0);
    }
    if msg == WM_CLOSE {
        // `taskkill` without /F: destroying only this window would leave the app without an icon.
        crate::quit();
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn toggle(cursor: (i32, i32)) {
    if PANEL.with(|slot| slot.borrow().is_some()) {
        close();
        return;
    }
    // A right-click on the icon first takes the focus from the open panel, which
    // closes it; that same click must not open it again.
    if CLOSED_AT
        .get()
        .is_some_and(|at| at.elapsed() < Duration::from_millis(400))
    {
        return;
    }
    open(cursor);
}

fn open(cursor: (i32, i32)) {
    CREATING_PANEL.set(true);
    let window = TrayPanel::new();
    CREATING_PANEL.set(false);
    let Ok(window) = window else {
        return;
    };
    crate::apply_theme(&window.global::<Theme>());
    wire(&window);
    window.window().on_winit_window_event(|_, event| {
        if matches!(event, winit::event::WindowEvent::Focused(false)) {
            close();
        }
        EventResult::Propagate
    });
    let tick = slint::Timer::default();
    tick.start(slint::TimerMode::Repeated, Duration::from_secs(1), refresh);
    let mut panel = Panel {
        window,
        cursor,
        flyout: hidden_icons_flyout(cursor),
        placed: None,
        shown: None,
        _tick: tick,
        _click_away: None,
    };
    panel.update();
    let _ = panel.window.show();
    // The text wraps to the width set above, which changes the height: place again
    // now instead of at the next tick, or the panel opens partly below the screen.
    panel.place();
    panel._click_away = ClickAway::install();
    // Slint creates the real window when this event-loop turn ends, so the border
    // colour and the keyboard focus (for Escape) wait for it.
    let weak = panel.window.as_weak();
    let _ = slint::spawn_local(async move {
        let Some(window) = weak.upgrade() else {
            return;
        };
        if let Ok(frame) = window.window().winit_window().await {
            // The size set before the window existed was scaled for the monitor it was
            // created on, which can have another DPI than the one it opens on.
            PANEL.with(|slot| {
                if let Some(panel) = slot.borrow_mut().as_mut() {
                    panel.placed = None;
                    panel.place();
                }
            });
            crate::paint_frame(window.window(), &window.global::<Theme>());
            frame.focus_window();
        }
    });
    PANEL.with(|slot| *slot.borrow_mut() = Some(panel));
}

/// Closes the panel from a fresh event-loop turn: this often runs inside one of its own callbacks.
pub(crate) fn close() {
    slint::Timer::single_shot(Duration::ZERO, || {
        if let Some(panel) = PANEL.with(|slot| slot.borrow_mut().take()) {
            CLOSED_AT.set(Some(Instant::now()));
            let _ = panel.window.hide();
        }
    });
}

/// Shows the current status and settings if the panel is open.
pub(crate) fn refresh() {
    PANEL.with(|slot| {
        if let Some(panel) = slot.borrow_mut().as_mut() {
            panel.update();
        }
    });
}

fn wire(window: &TrayPanel) {
    window.on_toggle_pause(|| {
        let paused = crate::read_settings().is_ok_and(|s| s.paused_until_ms > crate::now_ms());
        if paused {
            crate::resume();
        } else {
            crate::pause(0);
        }
    });
    window.on_pause(|minutes| crate::pause(minutes.max(0) as u64));
    window.on_toggle_hide(|| {
        let hidden = crate::read_settings().is_ok_and(|s| s.hide_model);
        crate::set_hide_model(!hidden);
    });
    window.on_discord_clicked(|| {
        let action = PANEL.with(|slot| {
            slot.borrow()
                .as_ref()
                .and_then(|panel| panel.shown.as_ref().map(|view| view.discord_action))
        });
        match action {
            Some("resume") => crate::resume(),
            Some("reconnect") => crate::daemon::request_reconnect(),
            _ => {}
        }
    });
    window.on_open_codex(|| {
        close();
        let _ = crate::open_codex();
    });
    window.on_open_cli(|| {
        close();
        let _ = crate::open_codex_cli();
    });
    window.on_open_settings(|| {
        close();
        crate::open_settings();
    });
    window.on_open_update(|| {
        close();
        let _ = crate::open_link("release");
    });
    window.on_quit(crate::quit);
    window.on_dismiss(close);
}

impl Panel {
    fn update(&mut self) {
        let status = crate::parse_status_line(&crate::read_status_line());
        let settings = crate::read_settings().unwrap_or_default();
        let view = view::panel_view(
            &status,
            &settings,
            crate::monitor::latest_version(),
            crate::now_ms(),
        );
        if self.shown.as_ref() != Some(&view) {
            let window = &self.window;
            window.set_model_line(view.model_line.as_str().into());
            window.set_pill(view.pill.into());
            window.set_pill_kind(view.pill_kind);
            window.set_has_hero(view.hero.is_some());
            if let Some(hero) = &view.hero {
                window.set_hero(Limit {
                    figure: hero.figure.as_str().into(),
                    caption: hero.caption.as_str().into(),
                    percent: hero.percent,
                    level: hero.level,
                    reset_in: hero.reset_in.as_str().into(),
                    reset_date: hero.reset_date.as_str().into(),
                });
            }
            window.set_plan(view.plan.as_str().into());
            window.set_banner(view.banner.as_str().into());
            window.set_banner_level(view.banner_level);
            window.set_facts(ModelRc::new(VecModel::from(
                view.facts
                    .iter()
                    .map(|(label, value)| Fact {
                        label: label.as_str().into(),
                        value: value.as_str().into(),
                    })
                    .collect::<Vec<_>>(),
            )));
            window.set_paused(view.paused);
            window.set_pause_label(view.pause_label.as_str().into());
            window.set_hide_model(view.hide_model);
            window.set_update(view.update.as_str().into());
            window.set_discord_pre(view.discord[0].as_str().into());
            window.set_discord_user(view.discord[1].as_str().into());
            window.set_discord_post(view.discord[2].as_str().into());
            window.set_discord_action(match view.discord_action {
                "reconnect" => "Reconnect".into(),
                "resume" => "Resume".into(),
                _ => "".into(),
            });
            self.shown = Some(view);
        }
        self.place();
    }

    /// Sizes the window to its content and anchors it next to the tray icon.
    fn place(&mut self) {
        let height = self.window.get_wanted_height();
        let (work, scale, edge) = monitor_work_area(self.cursor);
        let wanted = Some((height, work, scale, edge));
        if self.placed == wanted {
            return;
        }
        self.placed = wanted;
        // 12px off the taskbar and the screen edges, like Windows 11's own flyouts.
        let margin = (12.0 * scale).round() as i32;
        let size = (
            (PANEL_WIDTH * scale).round() as i32,
            (height * scale).round() as i32,
        );
        let (anchor, area) = match self.flyout {
            Some(flyout) => (
                ((flyout.0 + flyout.2) / 2, (flyout.1 + flyout.3) / 2),
                area_beside(flyout, work, edge),
            ),
            None => (self.cursor, work),
        };
        let (x, y) = panel_position(anchor, size, area, margin, edge);
        let window = self.window.window();
        window.set_size(slint::PhysicalSize::new(size.0 as u32, size.1 as u32));
        window.set_position(slint::PhysicalPosition::new(x, y));
        PANEL_RECT.set((x, y, x + size.0, y + size.1));
    }
}

/// The work area (left, top, right, bottom) of the monitor under `point`, its
/// scale factor, and the screen edge the taskbar sits on (`ABE_*`: 0 left,
/// 1 top, 2 right, 3 bottom).
fn monitor_work_area(point: (i32, i32)) -> ((i32, i32, i32, i32), f32, u32) {
    use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETTASKBARPOS, APPBARDATA};
    unsafe {
        let monitor = MonitorFromPoint(
            POINT {
                x: point.0,
                y: point.1,
            },
            MONITOR_DEFAULTTONEAREST,
        );
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let r = info.rcWork;
            (r.left, r.top, r.right, r.bottom)
        } else {
            (i32::MIN / 2, i32::MIN / 2, i32::MAX / 2, i32::MAX / 2)
        };
        let mut bar = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            ..Default::default()
        };
        // An auto-hiding taskbar slides away once the panel has the focus, so
        // no room is kept for it: the gap it would leave reads as a misplaced panel.
        let edge = if SHAppBarMessage(ABM_GETTASKBARPOS, &mut bar) != 0 {
            bar.uEdge
        } else {
            3
        };
        let (mut dpi_x, mut dpi_y) = (96, 96);
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        (work, dpi_x as f32 / 96.0, edge)
    }
}

/// The open hidden-icons flyout (left, top, right, bottom), if `cursor` is on it.
fn hidden_icons_flyout(cursor: (i32, i32)) -> Option<(i32, i32, i32, i32)> {
    // Windows 11, then Windows 10.
    [
        w!("TopLevelWindowForOverflowXamlIsland"),
        w!("NotifyIconOverflowWindow"),
    ]
    .into_iter()
    .find_map(|class| unsafe {
        let window = FindWindowW(class, None).ok()?;
        let mut rect = RECT::default();
        GetWindowRect(window, &mut rect).ok()?;
        let rect = (rect.left, rect.top, rect.right, rect.bottom);
        (IsWindowVisible(window).as_bool() && rect_contains(rect, cursor)).then_some(rect)
    })
}

/// The part of the `work` area left free by a `flyout` docked to the taskbar's `edge`.
fn area_beside(
    flyout: (i32, i32, i32, i32),
    work: (i32, i32, i32, i32),
    edge: u32,
) -> (i32, i32, i32, i32) {
    let (left, top, right, bottom) = work;
    match edge {
        0 => (left.max(flyout.2), top, right, bottom),
        1 => (left, top.max(flyout.3), right, bottom),
        2 => (left, top, right.min(flyout.0), bottom),
        _ => (left, top, right, bottom.min(flyout.1)),
    }
}

/// Top-left corner of a panel of `size` opened from a tray click at `cursor`.
/// It docks `margin` away from the taskbar's `edge` and is centred on the
/// cursor along it. The cursor's distance from the taskbar is ignored.
fn panel_position(
    cursor: (i32, i32),
    size: (i32, i32),
    work: (i32, i32, i32, i32),
    margin: i32,
    edge: u32,
) -> (i32, i32) {
    let (left, top) = (work.0 + margin, work.1 + margin);
    let right = (work.2 - margin - size.0).max(left);
    let bottom = (work.3 - margin - size.1).max(top);
    let x = (cursor.0 - size.0 / 2).clamp(left, right);
    let y = (cursor.1 - size.1 / 2).clamp(top, bottom);
    match edge {
        0 => (left, y),
        1 => (x, top),
        2 => (right, y),
        _ => (x, bottom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_floats_next_to_the_taskbar_on_every_edge() {
        let size = (480, 600);
        // Bottom taskbar: 12px above it, centred on the icon.
        assert_eq!(
            panel_position((1500, 1060), size, (0, 0, 1920, 1032), 12, 3),
            (1260, 420)
        );
        // A click 150px above the taskbar: still docked.
        assert_eq!(
            panel_position((1800, 880), size, (0, 0, 1920, 1032), 12, 3),
            (1428, 420)
        );
        // Top taskbar: 12px below it.
        assert_eq!(
            panel_position((1500, 20), size, (0, 48, 1920, 1080), 12, 1),
            (1260, 60)
        );
        // Left and right taskbars: 12px beside them.
        assert_eq!(
            panel_position((30, 500), size, (60, 0, 1920, 1080), 12, 0),
            (72, 200)
        );
        assert_eq!(
            panel_position((1900, 1070), size, (0, 0, 1860, 1080), 12, 2),
            (1368, 468)
        );
        // A monitor left of the main one has negative coordinates.
        assert_eq!(
            panel_position((-50, 1060), size, (-1920, 0, 0, 1040), 12, 3),
            (-492, 428)
        );
    }

    #[test]
    fn panel_stacks_on_the_hidden_icons_flyout() {
        let (work, size) = ((0, 0, 2560, 1440), (320, 450));
        let flyout = (1254, 1241, 1488, 1395);
        let area = area_beside(flyout, work, 3);
        // 12px above the flyout and centred on it.
        assert_eq!(panel_position((1371, 1318), size, area, 12, 3), (1211, 779));
        // The other taskbar edges push the panel the other ways.
        assert_eq!(area_beside((60, 900, 200, 1000), work, 0).0, 200);
        assert_eq!(area_beside((1254, 48, 1488, 200), work, 1).1, 200);
        assert_eq!(area_beside((2360, 900, 2500, 1000), work, 2).2, 2360);
    }

    #[test]
    fn a_click_outside_the_panel_is_told_apart_from_one_inside() {
        let rect = (1260, 420, 1740, 1020);
        assert!(rect_contains(rect, (1260, 420)));
        assert!(rect_contains(rect, (1739, 1019)));
        // The right and bottom edges are the first pixels outside.
        assert!(!rect_contains(rect, (1740, 700)));
        assert!(!rect_contains(rect, (1500, 1020)));
        assert!(!rect_contains(rect, (1259, 700)));
        assert!(!rect_contains(rect, (30, 1430)));
    }

    #[test]
    fn icon_size_must_match_its_pixels() {
        let pixels = [0u8; 16];
        let icon = icon_handle(&pixels, 2, 2).unwrap();
        unsafe { DestroyIcon(icon) }.unwrap();
        for (width, height) in [(0, 2), (2, 0), (0, 0), (2, 3), (4, 2), (1, 1)] {
            assert!(icon_handle(&pixels, width, height).is_err());
        }
        assert!(icon_handle(&[], 0, 0).is_err());
        assert!(icon_handle(&pixels, u32::MAX, u32::MAX).is_err());
        assert!(icon_handle(&pixels, 1 << 31, 1 << 31).is_err());
    }

    #[test]
    fn tray_picture_decodes_to_rgba() {
        let (pixels, width, height) = tray_rgba().unwrap();
        assert_eq!(pixels.len(), (width * height * 4) as usize);
    }
}
