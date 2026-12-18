//! The 5250 text's size (Phase 45, D68): chosen or following the window (R-UI-45), larger and smaller
//! (R-UI-46), and the window taking the screen's size (R-UI-47). The screen widget measures; this decides.

use egui::Vec2;
use serde::{Deserialize, Serialize};

/// How large the 5250 text is drawn (R-UI-45).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSize {
    /// The largest that fits the space, as before Phase 45.
    #[default]
    Follows,
    /// This many points, or the largest that fits when the space is too small for it.
    Chosen(u8),
}

/// The sizes a user can choose, in points.
pub const SIZES: std::ops::RangeInclusive<u8> = 8..=36;
/// The size *Chosen* starts at when no size was shown yet.
pub const FIRST_CHOSEN: u8 = 14;

impl TextSize {
    /// The size in points this asks for at most; `None` follows the window.
    pub fn points(self) -> Option<f32> {
        match self {
            Self::Follows => None,
            Self::Chosen(size) => Some(f32::from(size.clamp(*SIZES.start(), *SIZES.end()))),
        }
    }

    /// *Chosen* at `shown` points rounded, for the settings' switch from following the window.
    pub fn chosen_from(shown: Option<f32>) -> Self {
        Self::Chosen(shown.map_or(FIRST_CHOSEN, |s| clamp_points(s.round())))
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped into SIZES first"
)]
fn clamp_points(points: f32) -> u8 {
    points.clamp(f32::from(*SIZES.start()), f32::from(*SIZES.end())) as u8
}

/// A change of size asked for by a key, the wheel, the View menu or the header (R-UI-46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zoom {
    Larger,
    Smaller,
    /// Back to following the window.
    Follow,
}

impl Zoom {
    /// What the View menu, Settings ▸ Keyboard and the shortcut sheet call it.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Larger => "Larger text",
            Self::Smaller => "Smaller text",
            Self::Follow => "Text follows the window",
        }
    }
}

/// What the screen widget drew last frame: the size shown, the largest that fits, and the space it had.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fitted {
    /// The text's size, in points.
    pub shown: f32,
    /// The largest size that fits the space.
    pub largest: f32,
    /// The space the screen had, and the screen drawn in it.
    pub space: Vec2,
    pub grid: Vec2,
    /// The window's inner size in the same frame: a resize asked for later starts from these three, so a
    /// second ask before the first is done asks for the same size (R-UI-47).
    pub window: Vec2,
    pub rows: usize,
    pub columns: usize,
}

/// Why a size change did nothing (R-UI-46), for the status bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Largest,
    Smallest,
    /// The window would not fit on the display.
    Display,
    /// The window may not grow and the space is full.
    Window,
}

impl Refusal {
    pub fn text(self) -> String {
        match self {
            Self::Largest => format!("The text is as large as it goes ({} pt)", SIZES.end()),
            Self::Smallest => format!("The text is as small as it goes ({} pt)", SIZES.start()),
            Self::Display => "No room on the display for larger text".to_owned(),
            Self::Window => "No room for larger text: make the window larger".to_owned(),
        }
    }
}

/// The size `zoom` asks for, from the size `shown`: one whole point larger or smaller (R-UI-46).
pub fn stepped(zoom: Zoom, shown: f32) -> Result<TextSize, Refusal> {
    let size = match zoom {
        Zoom::Follow => return Ok(TextSize::Follows),
        Zoom::Larger => shown.floor() + 1.0,
        Zoom::Smaller => shown.ceil() - 1.0,
    };
    if size > f32::from(*SIZES.end()) {
        Err(Refusal::Largest)
    } else if size < f32::from(*SIZES.start()) {
        Err(Refusal::Smallest)
    } else {
        Ok(TextSize::Chosen(clamp_points(size)))
    }
}

/// The window's inner size at which a screen of `grid` fills the space exactly, from the window's `inner`
/// size now and the `space` the screen has in it: the header, bars and margins keep their size (R-UI-47).
pub fn window_for(inner: Vec2, space: Vec2, grid: Vec2) -> Vec2 {
    (inner + grid - space).ceil()
}

/// A size in points as the status bar says it: "16", "15.5" (R-UI-46).
fn points(size: f32) -> String {
    if size.fract() == 0.0 {
        format!("{size:.0}")
    } else {
        format!("{size:.1}")
    }
}

/// The window's inner size, in egui's points. Not `ViewportInfo::inner_rect`: Wayland tells no window its
/// place, so egui has none there (`WSLg` among them); egui's whole area is the window's inside everywhere.
pub fn window_size(input: &egui::InputState) -> Vec2 {
    input.viewport_rect().size()
}

/// How long the window's size must stay the same before a resize counts as ended (R-UI-47).
pub const SETTLE: f64 = 0.5;
/// How long the status bar's note lasts, in seconds (R-UI-46).
pub const NOTE: f64 = 2.0;

/// Watches the window's size frame by frame, telling the user's resizes from Parley's own (R-UI-47).
#[derive(Debug, Default)]
pub struct Watch {
    last: Option<Vec2>,
    /// The user changed the size at this time (egui's clock); the window fits once it settles.
    changed_at: Option<f64>,
    /// The size Parley asked for, and when: that change is not the user's.
    asked: Option<(Vec2, f64)>,
}

impl Watch {
    /// Notes the window's `inner` size at `now`; true once a resize by the user has settled. `watching` is
    /// false while the window is maximised or full screen, the start screen shows or the setting is off: a
    /// change then only moves the mark.
    pub fn settled(&mut self, inner: Vec2, now: f64, watching: bool) -> bool {
        let changed = self.last.is_some_and(|last| !same(last, inner));
        self.last = Some(inner);
        if let Some((size, when)) = self.asked {
            // A window manager may give a size near the one asked, a frame or two later.
            if same(size, inner) || now - when > 1.0 {
                self.asked = None;
            }
            if changed {
                return false;
            }
        }
        if !watching {
            self.changed_at = None;
            return false;
        }
        if changed {
            self.changed_at = Some(now);
        }
        match self.changed_at {
            Some(at) if now - at >= SETTLE => {
                self.changed_at = None;
                true
            }
            _ => false,
        }
    }

    /// A resize by the user waits to settle: the frame should come again.
    pub fn waiting(&self) -> bool {
        self.changed_at.is_some()
    }

    /// Parley asked the window for `size` at `now`.
    pub fn ask(&mut self, size: Vec2, now: f64) {
        self.asked = Some((size, now));
    }
}

/// Two window sizes the same, give or take the rounding to pixels.
fn same(a: Vec2, b: Vec2) -> bool {
    (a - b).abs().max_elem() < 2.0
}

/// What the status bar says for a while after a size change (R-UI-46).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Note {
    /// The size and the screen's.
    Shown,
    Refused(Refusal),
}

/// What the window's manager says of it this frame.
#[derive(Debug, Clone, Copy)]
struct Window {
    inner: Vec2,
    /// Neither maximised nor full screen: Parley may size it.
    free: bool,
    /// The largest inner size that fits on the display.
    most: Vec2,
}

impl Window {
    fn of(ctx: &egui::Context) -> Option<Self> {
        ctx.input(|i| {
            let info = i.viewport();
            let inner = window_size(i);
            if inner.x <= 0.0 || inner.y <= 0.0 {
                return None;
            }
            let frame = info.outer_rect.map_or(Vec2::ZERO, |o| o.size() - inner);
            Some(Self {
                inner,
                free: !info.maximized.unwrap_or(false) && !info.fullscreen.unwrap_or(false),
                most: info.monitor_size.map_or(Vec2::INFINITY, |m| m - frame),
            })
        })
    }
}

impl crate::ParleyUi {
    /// Carries out a size change from a key, the wheel, the View menu or the header (R-UI-46). Not on the
    /// start screen.
    pub(crate) fn zoom(&mut self, ctx: &egui::Context, zoom: Zoom) {
        let Some(fitted) = self.view.fitted else {
            return;
        };
        let note = match self.zoomed(ctx, zoom, &fitted) {
            Ok(size) => {
                self.settings.screen_text = size;
                Note::Shown
            }
            Err(refusal) => Note::Refused(refusal),
        };
        self.size_note = Some((note, ctx.input(|i| i.time) + NOTE));
    }

    /// The size `zoom` asks for, if there is room for it.
    fn zoomed(
        &self,
        ctx: &egui::Context,
        zoom: Zoom,
        fitted: &Fitted,
    ) -> Result<TextSize, Refusal> {
        let size = stepped(zoom, fitted.shown)?;
        let (Zoom::Larger, Some(points)) = (zoom, size.points()) else {
            return Ok(size);
        };
        let grid = crate::terminal::grid_size(ctx, points, fitted.rows, fitted.columns);
        if grid.x <= fitted.space.x + 0.01 && grid.y <= fitted.space.y + 0.01 {
            return Ok(size);
        }
        let window = Window::of(ctx).filter(|w| w.free && self.settings.window_fits_screen);
        let Some(window) = window else {
            return Err(Refusal::Window);
        };
        let wanted = window_for(fitted.window, fitted.space, grid);
        if wanted.x > window.most.x || wanted.y > window.most.y {
            return Err(Refusal::Display);
        }
        Ok(size)
    }

    /// Each frame, before the panels: once the user's resize settles, or after the size or the setting
    /// changed, the window takes the screen's size (R-UI-47). `shown`: a session's screen is shown.
    pub(crate) fn follow_window(&mut self, ctx: &egui::Context, shown: bool) {
        let Some(window) = Window::of(ctx) else {
            return;
        };
        let now = ctx.input(|i| i.time);
        let on = shown && window.free && self.settings.window_fits_screen;
        let mut fit = false;
        if self.size_watch.settled(window.inner, now, on) {
            // Dragging an edge chooses the size: the largest that fits the new window.
            if let (TextSize::Chosen(_), Some(fitted)) =
                (self.settings.screen_text, self.view.fitted)
            {
                self.settings.screen_text = TextSize::Chosen(clamp_points(fitted.largest.floor()));
            }
            fit = true;
        }
        if self.size_watch.waiting() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        let changed =
            (self.settings.screen_text, self.settings.window_fits_screen) != self.size_seen;
        let turned_on = self.settings.window_fits_screen && !self.size_seen.1;
        self.size_seen = (self.settings.screen_text, self.settings.window_fits_screen);
        if fit || (on && changed && (turned_on || self.settings.window_fits_screen)) {
            self.fit_window(ctx);
        }
    }

    /// The window takes the size at which the screen fills it (R-UI-47): at the chosen size, or the largest
    /// that fits now. Not while maximised or full screen, nor on the start screen.
    pub(crate) fn fit_window(&mut self, ctx: &egui::Context) {
        let (Some(window), Some(fitted)) = (Window::of(ctx), self.view.fitted) else {
            return;
        };
        if !window.free {
            return;
        }
        let points = self.settings.screen_text.points().unwrap_or(fitted.largest);
        let grid = crate::terminal::grid_size(ctx, points, fitted.rows, fitted.columns);
        let wanted = window_for(fitted.window, fitted.space, grid).min(window.most);
        if !same(wanted, window.inner) {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(wanted));
            self.size_watch.ask(wanted, ctx.input(|i| i.time));
        }
    }

    /// What the status bar says about the size now, if anything (R-UI-46).
    pub(crate) fn size_note(&self, now: f64) -> Option<String> {
        let (note, until) = self.size_note?;
        if now >= until {
            return None;
        }
        Some(match note {
            Note::Refused(refusal) => refusal.text(),
            Note::Shown => {
                let fitted = self.view.fitted?;
                let size = points(fitted.shown);
                match self.settings.screen_text {
                    TextSize::Follows => format!("Text follows the window · {size} pt"),
                    TextSize::Chosen(_) => {
                        format!("Text {size} pt · {} × {}", fitted.rows, fitted.columns)
                    }
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn larger_and_smaller_go_one_whole_point_from_the_size_shown_r_ui_46() {
        assert_eq!(stepped(Zoom::Larger, 15.5), Ok(TextSize::Chosen(16)));
        assert_eq!(stepped(Zoom::Larger, 16.0), Ok(TextSize::Chosen(17)));
        assert_eq!(stepped(Zoom::Smaller, 15.5), Ok(TextSize::Chosen(15)));
        assert_eq!(stepped(Zoom::Smaller, 16.0), Ok(TextSize::Chosen(15)));
        assert_eq!(stepped(Zoom::Follow, 16.0), Ok(TextSize::Follows));
    }

    #[test]
    fn the_sizes_stop_at_8_and_36_points_r_ui_46() {
        assert_eq!(stepped(Zoom::Larger, 36.0), Err(Refusal::Largest));
        assert_eq!(stepped(Zoom::Smaller, 8.0), Err(Refusal::Smallest));
        // A size that follows the window may be outside them; a step comes back inside.
        assert_eq!(stepped(Zoom::Smaller, 50.0), Err(Refusal::Largest));
        assert_eq!(stepped(Zoom::Larger, 6.0), Err(Refusal::Smallest));
        assert_eq!(stepped(Zoom::Larger, 7.5), Ok(TextSize::Chosen(8)));
    }

    #[test]
    fn choosing_starts_from_the_size_shown_rounded_r_ui_45() {
        assert_eq!(TextSize::chosen_from(Some(15.5)), TextSize::Chosen(16));
        assert_eq!(TextSize::chosen_from(Some(60.0)), TextSize::Chosen(36));
        assert_eq!(TextSize::chosen_from(None), TextSize::Chosen(FIRST_CHOSEN));
        assert_eq!(TextSize::Chosen(200).points(), Some(36.0));
        assert_eq!(TextSize::Follows.points(), None);
    }

    #[test]
    fn the_window_keeps_its_bars_and_loses_the_bands_r_ui_47() {
        let inner = Vec2::new(1000.0, 640.0);
        let space = Vec2::new(972.0, 540.0);
        let grid = Vec2::new(880.0, 540.0);
        assert_eq!(window_for(inner, space, grid), Vec2::new(908.0, 640.0));
        let larger = Vec2::new(990.0, 600.0);
        assert_eq!(window_for(inner, space, larger), Vec2::new(1018.0, 700.0));
    }

    #[test]
    fn a_resize_counts_once_the_size_stays_for_half_a_second_r_ui_47() {
        let mut watch = Watch::default();
        let small = Vec2::new(800.0, 600.0);
        let large = Vec2::new(900.0, 650.0);
        assert!(
            !watch.settled(small, 0.0, true),
            "the first size is no change"
        );
        assert!(!watch.settled(large, 1.0, true));
        assert!(watch.waiting());
        assert!(
            !watch.settled(Vec2::new(910.0, 650.0), 1.2, true),
            "still dragging"
        );
        assert!(!watch.settled(Vec2::new(910.0, 650.0), 1.5, true));
        assert!(watch.settled(Vec2::new(910.0, 650.0), 1.8, true));
        assert!(!watch.waiting());
        assert!(
            !watch.settled(Vec2::new(910.0, 650.0), 3.0, true),
            "once only"
        );
    }

    #[test]
    fn parleys_own_resize_and_a_maximised_window_are_not_the_users_r_ui_47() {
        let mut watch = Watch::default();
        watch.settled(Vec2::new(800.0, 600.0), 0.0, true);
        watch.ask(Vec2::new(880.0, 620.0), 0.1);
        assert!(!watch.settled(Vec2::new(880.5, 620.0), 0.2, true));
        assert!(!watch.settled(Vec2::new(880.5, 620.0), 1.0, true));
        assert!(!watch.waiting());
        // Maximised: the change is noted, not fitted, also after it settles.
        assert!(!watch.settled(Vec2::new(1900.0, 1000.0), 2.0, false));
        assert!(!watch.settled(Vec2::new(1900.0, 1000.0), 3.0, false));
        assert!(!watch.waiting());
    }
}
