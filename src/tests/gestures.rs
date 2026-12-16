use super::*;

/// The detail pages listen for a rightward pull as the back button. On a trackpad the same
/// pull arrives as a horizontal wheel gesture: right past the threshold returns, while short,
/// leftward, vertical and momentum gestures leave the page alone.
#[test]
fn trackpad_swipe_right_on_a_back_page_returns() {
    let mut state = State::with_fixtures();
    state.screen = Screen::About;
    let mut r = rt(state);
    r.settle_all();
    let [x, y, w, h] = r.presented("screen/about").expect("About page").0;
    let at = (x + w / 2.0, y + h / 2.0);

    trackpad_scroll(&mut r, at, 40.0, 0.0);
    assert_eq!(
        r.state.screen,
        Screen::About,
        "a short trackpad pull does not go back"
    );

    trackpad_scroll(&mut r, at, -140.0, 0.0);
    assert_eq!(
        r.state.screen,
        Screen::About,
        "a leftward trackpad swipe does not go back"
    );

    trackpad_scroll(&mut r, at, 0.0, 140.0);
    assert_eq!(
        r.state.screen,
        Screen::About,
        "a downward trackpad swipe scrolls instead of going back"
    );

    trackpad_momentum(&mut r, at, 140.0, 0.0);
    assert_eq!(
        r.state.screen,
        Screen::About,
        "post-lift momentum does not go back"
    );

    trackpad_scroll(&mut r, at, 140.0, 0.0);
    assert_eq!(
        r.state.screen,
        Screen::Settings,
        "a rightward trackpad swipe returns like the back button"
    );
}

/// A mouse wheel has no gesture phases. A short burst that pauses starts over instead of
/// carrying its travel across separate scrolls; a continuous run accumulates and fires once.
#[test]
fn unphased_wheel_accumulates_only_within_one_short_run() {
    let key = fixture_key(0);
    let card = format!("code/{key}");
    let mut r = rt(State::with_fixtures());
    r.settle_all();
    let [x, y, w, h] = r.presented(&card).expect("the first card").0;
    let at = (x + w / 2.0, y + h / 2.0);
    let send = |r: &mut Runtime<State>, dx: f32| {
        r.wheel_event(WheelEvent::new(dx, 0.0).at(at.0, at.1).precise(true));
        r.frame(1.0 / 60.0);
    };

    send(&mut r, -50.0);
    r.frame(0.3);
    send(&mut r, -50.0);
    r.settle_all();
    assert!(
        r.state.swipe.is_none(),
        "a pause over 0.25 s resets the unphased wheel accumulator"
    );

    r.frame(0.3);
    send(&mut r, -50.0);
    send(&mut r, -50.0);
    r.settle_all();
    assert!(
        r.state
            .swipe
            .as_ref()
            .is_some_and(|w| w.key == key && w.is_open()),
        "rapid unphased wheel deltas add up to the swipe threshold"
    );

    // A touchscreen two-finger pan reaches on_wheel with touch == true; the swipe regions
    // already see touch pans through their drag handlers and must ignore this copy.
    r.state.swipe = None;
    settle(&mut r);
    r.frame(0.1);
    let send_touch = |r: &mut Runtime<State>, phase: GesturePhase, dx: f32| {
        r.wheel_event(
            WheelEvent::new(dx, 0.0)
                .at(at.0, at.1)
                .phase(phase)
                .precise(true)
                .touch(true),
        );
        r.frame(1.0 / 60.0);
    };
    send_touch(&mut r, GesturePhase::Began, 0.0);
    send_touch(&mut r, GesturePhase::Moved, -140.0);
    send_touch(&mut r, GesturePhase::Ended, 0.0);
    r.settle_all();
    assert!(
        r.state.swipe.is_none(),
        "WheelEvent::touch == true is ignored by the trackpad recogniser"
    );
}
