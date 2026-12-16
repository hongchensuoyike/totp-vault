//! Touch and trackpad page gestures: back swipe, tappable slider thresholds and the
//! wheel recogniser that lets a two-finger trackpad swipe take the same action as a drag.

use rune::{col, Drag, El, GesturePhase, Phase, Tx, WheelEvent};

use crate::model::{State, SwipeAxis};

/// How far right a page drag travels before its release counts as the back button. A
/// short nudge springs back, as a card's swipe does; the gesture is never a tap.
pub const BACK_SWIPE_MIN: f32 = 64.0;

/// How far down a vertical pull may travel before it counts as a downward page gesture.
pub const SWIPE_DOWN_MIN: f32 = 88.0;

/// The direction of a page swipe, shared by touch drags and trackpad wheel gestures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageSwipe {
    Left,
    Right,
    Down,
}

/// Reads a trackpad two-finger scroll as a page swipe. Horizontal travel past `side_pt` acts
/// as [`PageSwipe::Left`] or [`PageSwipe::Right`]; when `down` is set, downward vertical
/// travel past [`SWIPE_DOWN_MIN`] acts as [`PageSwipe::Down`]. Any other vertical wheel
/// declines (`false`) so the page's scroll view keeps it. A phased gesture (macOS/iOS
/// trackpad) picks its axis once from its opening motion and fires at most once; an unphased
/// wheel that pauses starts a fresh run. Returns true when the event belonged to the swipe.
pub fn wheel_page_swipe<F>(
    s: &mut State,
    tx: &mut Tx,
    ev: WheelEvent,
    down: bool,
    side_pt: f32,
    act: F,
) -> bool
where
    F: FnOnce(&mut State, &mut Tx, PageSwipe),
{
    // A coast after the fingers lift is momentum, not a second swipe; touchscreen pans already
    // arrive through their drag handlers.
    if ev.momentum || ev.touch {
        return false;
    }
    let now = ev
        .time
        .filter(|t| t.is_finite())
        .unwrap_or_else(|| tx.clock());
    let mut fire: Option<PageSwipe> = None;
    let mut claimed = false;
    {
        let swipe = &mut s.trackpad;
        match ev.phase {
            GesturePhase::Began => {
                swipe.reset();
                swipe.phased = true;
            }
            GesturePhase::Ended => {
                let was = swipe.phased
                    && (swipe.axis == SwipeAxis::Horizontal
                        || (down && swipe.axis == SwipeAxis::Vertical));
                swipe.reset();
                return was;
            }
            GesturePhase::Moved => {}
        }
        let had_unphased_delta =
            swipe.at > 0.0 || swipe.dx != 0.0 || swipe.dy != 0.0 || swipe.fired;
        if !swipe.phased && had_unphased_delta && (now - swipe.at).abs() > 0.25 {
            swipe.reset();
        }
        swipe.at = now;
        let (dx, dy) = (ev.dx, ev.dy);
        if dx == 0.0 && dy == 0.0 {
            return swipe.axis == SwipeAxis::Horizontal
                || (down && swipe.axis == SwipeAxis::Vertical);
        }
        if swipe.phased && swipe.axis == SwipeAxis::None {
            if dx.abs() > dy.abs() {
                swipe.axis = SwipeAxis::Horizontal;
            } else if down && dy > 0.0 {
                swipe.axis = SwipeAxis::Vertical;
            } else {
                // Mostly vertical up (or down on a page with no downward pull): leave the
                // entire gesture to the scroll view.
                swipe.axis = SwipeAxis::Ignored;
                return false;
            }
        }
        if swipe.axis == SwipeAxis::Ignored {
            return false;
        }
        let horizontal = if swipe.phased {
            swipe.axis == SwipeAxis::Horizontal
        } else {
            dx.abs() > dy.abs()
        };
        if horizontal {
            if !swipe.fired {
                swipe.dx += dx;
                if swipe.dx.abs() >= side_pt {
                    fire = Some(if swipe.dx > 0.0 {
                        PageSwipe::Right
                    } else {
                        PageSwipe::Left
                    });
                    if swipe.phased {
                        swipe.fired = true;
                        swipe.dx = 0.0;
                    } else {
                        swipe.reset();
                    }
                }
            }
            claimed = true;
        } else if down && dy > 0.0 {
            if !swipe.fired {
                swipe.dy += dy;
                if swipe.dy >= SWIPE_DOWN_MIN {
                    fire = Some(PageSwipe::Down);
                    if swipe.phased {
                        swipe.fired = true;
                        swipe.dy = 0.0;
                    } else {
                        swipe.reset();
                    }
                }
            }
            claimed = true;
        }
    }
    if let Some(way) = fire {
        act(s, tx, way);
    }
    claimed
}

/// Wrap a screen that has a back button so a left-to-right drag anywhere on it returns,
/// exactly as that button does. Sideways is the gesture's axis, so the page under it still
/// pans vertically and a card's own swipe keeps its press.
///
/// The state decides which screens to wrap ([`crate::model::Screen::has_back`]), so the gesture exists
/// exactly where the button is drawn. Touch and mouse both work: a finger is claimed once it
/// leaves the touch slop, a mouse once it travels past the drag threshold. Two fingers on a
/// trackpad report a wheel gesture instead, which takes the same trip through
/// [`wheel_page_swipe`].
pub fn back_swipe(screen: El) -> El {
    col()
        .key("back-swipe")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .touch_drag_axis(true)
        .claims_drag_axis(true)
        .on_drag(|s: &mut State, d: &mut Drag, _tx: &mut rune::Tx| {
            // Only a release that travelled far enough to the right returns: a pull that
            // comes back, a leftward swipe or a cancelled gesture does nothing.
            if d.phase == Phase::Up && !d.cancelled() && d.dx >= BACK_SWIPE_MIN && d.dx > d.dy.abs()
            {
                s.back();
            }
        })
        .on_wheel(|s: &mut State, ev: WheelEvent, tx: &mut Tx| {
            wheel_page_swipe(s, tx, ev, false, BACK_SWIPE_MIN, |s, _tx, way| {
                if way == PageSwipe::Right {
                    s.back();
                }
            })
        })
        .child(screen)
}
