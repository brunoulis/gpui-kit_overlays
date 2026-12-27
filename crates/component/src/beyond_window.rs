//! Popup layers that extend past their window.
//!
//! A `deferred` layer stays in its window: the default engine cannot show it
//! beyond, and its input, focus and accessibility stay the window's.

use gpui::{App, Bounds, Deferred, Pixels, Window};

use crate::window_border::window_frame_bounds;

/// Lets a popup layer extend past its window.
pub(crate) trait ExtendBeyondWindow {
    /// Shows the layer beyond its window where the engine and platform can
    /// and the application allows it, in the window elsewhere.
    fn extend_beyond_window(self, cx: &App) -> Self;
}

impl ExtendBeyondWindow for Deferred {
    fn extend_beyond_window(self, _: &App) -> Self {
        self
    }
}

/// Whether [`ExtendBeyondWindow`] asks for layers to be shown beyond the window.
pub(crate) fn extends_beyond_window(_: &App) -> bool {
    false
}

/// While a layer shown beyond its window prepaints: the area it may be placed
/// in, in window coordinates. `None` for a layer in the window.
pub(crate) fn beyond_window_area(_: &Window) -> Option<Bounds<Pixels>> {
    None
}

/// While a layer prepaints: the height a popup in it can take. Beyond the window
/// that is the area's, or without limit where the platform places popups and
/// tells nothing of the screen; in the window it is the window's.
pub(crate) fn popup_room_height(window: &Window) -> Pixels {
    if let Some(area) = beyond_window_area(window) {
        return area.size.height;
    }
    // Only a layer shown beyond the window has a mask that reaches past it.
    let mask = window.content_mask().bounds.size.height;
    if mask > window.viewport_size().height {
        mask
    } else {
        window_frame_bounds(window).size.height
    }
}
