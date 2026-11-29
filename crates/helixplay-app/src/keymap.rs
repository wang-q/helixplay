//! One table from action to key, shared by the input handlers and the help card.
//!
//! Every shortcut the app answers to is a row of [`ROWS`]. The handlers ask
//! [`pressed`] instead of naming a `KeyCode`, and the card prints the caps
//! [`Row::caps`] derives from the very same codes, so a rebound key cannot leave
//! the card describing the old one.
//!
//! Two kinds of input stay outside the table on purpose. The bar's button has
//! no key, so it is a row with `keys` empty that prints a gesture name instead.
//! The gallery's own navigation (`↑`/`↓` select, `Enter` opens) is drawer-local:
//! the drawer prints its own hint, and those codes mean something else while
//! the drawer is shut.
//!
//! The codon wheel's click is not here either. It only exists on that one
//! screen, so the screen's own handout teaches it — a card row that is dead on
//! eighteen screens reads as a promise the app breaks.

use bevy::prelude::*;

use crate::loc::{Key, Loc};

/// What one key press asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Play or pause the replay.
    Play,
    /// One tick back.
    StepBack,
    /// One tick forward.
    StepForward,
    /// One notch faster.
    Faster,
    /// One notch slower.
    Slower,
    /// Back to the first tick.
    Restart,
    /// Open or close the gallery.
    Gallery,
    /// Next example of the open scene.
    Example,
    /// Chinese or English.
    Lang,
    /// Open or close the handout.
    Handout,
    /// Open or close the help card.
    Help,
    /// Hide or show the HUD.
    Hide,
    /// Windowed or fullscreen.
    Fullscreen,
    /// Write the window to disk.
    Shot,
    /// Close the topmost card, then the app.
    Close,
}

/// One row of the help card: the keys that share a description, and what each
/// of them does.
pub struct Row {
    /// Codes and the action each fires, printed left to right. Empty for the
    /// pointer row.
    pub keys: &'static [(KeyCode, Action)],
    /// Localized name of a pointer gesture; the row prints it instead of codes.
    pub gesture: Option<Key>,
    /// Description in the right cell.
    pub help: Key,
}

impl Row {
    /// Left cell of the card row: the key caps, or the gesture name in the
    /// active language.
    pub fn caps(&self, loc: &Loc) -> String {
        if let Some(gesture) = self.gesture {
            return loc.text(gesture).to_owned();
        }
        self.keys
            .iter()
            .map(|(code, _)| cap(*code).unwrap_or("?"))
            .collect::<Vec<_>>()
            .join(" / ")
    }

    /// True when this row operates the replay rather than the app.
    ///
    /// The help card hides these on a scene with one state: the keys are still
    /// bound (a still scene simply clamps them to nothing), but listing them
    /// beside a picture that cannot advance reads as a promise.
    pub fn plays(&self) -> bool {
        self.keys.iter().any(|(_, action)| {
            matches!(
                action,
                Action::Play
                    | Action::StepBack
                    | Action::StepForward
                    | Action::Faster
                    | Action::Slower
                    | Action::Restart
            )
        })
    }
}

/// The card, in display order: the bar's button first, then transport, then
/// the toggles, and the two function keys plus `Esc` last.
pub const ROWS: &[Row] = &[
    Row {
        keys: &[],
        gesture: Some(Key::HelpKnobName),
        help: Key::HelpKnob,
    },
    Row {
        keys: &[(KeyCode::Space, Action::Play)],
        gesture: None,
        help: Key::HelpPlay,
    },
    Row {
        keys: &[
            (KeyCode::ArrowLeft, Action::StepBack),
            (KeyCode::ArrowRight, Action::StepForward),
        ],
        gesture: None,
        // Shift is a modifier, not a second binding: `handle_keys` reads it to
        // step ten ticks instead of one. The hint lives in this description.
        help: Key::HelpStep,
    },
    Row {
        keys: &[
            (KeyCode::ArrowUp, Action::Faster),
            (KeyCode::ArrowDown, Action::Slower),
        ],
        gesture: None,
        help: Key::HelpSpeed,
    },
    Row {
        keys: &[(KeyCode::KeyR, Action::Restart)],
        gesture: None,
        help: Key::HelpRestart,
    },
    Row {
        keys: &[(KeyCode::KeyG, Action::Gallery)],
        gesture: None,
        help: Key::HelpGallery,
    },
    Row {
        keys: &[(KeyCode::KeyE, Action::Example)],
        gesture: None,
        help: Key::HelpExample,
    },
    Row {
        keys: &[(KeyCode::KeyL, Action::Lang)],
        gesture: None,
        help: Key::HelpLang,
    },
    Row {
        keys: &[(KeyCode::KeyT, Action::Handout)],
        gesture: None,
        help: Key::HelpHandout,
    },
    Row {
        keys: &[(KeyCode::KeyH, Action::Help)],
        gesture: None,
        help: Key::HelpSelf,
    },
    Row {
        keys: &[(KeyCode::Tab, Action::Hide)],
        gesture: None,
        help: Key::HelpHide,
    },
    Row {
        keys: &[(KeyCode::F11, Action::Fullscreen)],
        gesture: None,
        help: Key::HelpFullscreen,
    },
    Row {
        keys: &[(KeyCode::F12, Action::Shot)],
        gesture: None,
        help: Key::HelpShot,
    },
    Row {
        keys: &[(KeyCode::Escape, Action::Close)],
        gesture: None,
        help: Key::HelpClose,
    },
];

/// True when a key bound to `action` went down this frame.
pub fn pressed(keys: &ButtonInput<KeyCode>, action: Action) -> bool {
    ROWS.iter()
        .flat_map(|row| row.keys)
        .any(|(code, bound)| *bound == action && keys.just_pressed(*code))
}

/// How a key prints on the card. Only keys the table binds need a name; a test
/// checks that none is missing, and an unknown one prints `?` rather than
/// panicking mid-frame.
fn cap(code: KeyCode) -> Option<&'static str> {
    match code {
        KeyCode::Space => Some("Space"),
        KeyCode::Tab => Some("Tab"),
        KeyCode::Enter => Some("Enter"),
        KeyCode::Escape => Some("Esc"),
        KeyCode::ArrowLeft => Some("←"),
        KeyCode::ArrowRight => Some("→"),
        KeyCode::ArrowUp => Some("↑"),
        KeyCode::ArrowDown => Some("↓"),
        KeyCode::F11 => Some("F11"),
        KeyCode::F12 => Some("F12"),
        KeyCode::KeyE => Some("E"),
        KeyCode::KeyG => Some("G"),
        KeyCode::KeyH => Some("H"),
        KeyCode::KeyL => Some("L"),
        KeyCode::KeyR => Some("R"),
        KeyCode::KeyT => Some("T"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loc() -> Loc {
        Loc::default()
    }

    /// A row can be added with a code nobody gave a name to; the card would
    /// then print `?`, which is the one hint that the table grew without the
    /// printer.
    #[test]
    fn every_bound_key_prints_a_name() {
        for row in ROWS {
            for (code, _) in row.keys {
                assert!(cap(*code).is_some(), "{code:?} has no cap name");
            }
            assert!(
                !row.caps(&loc()).is_empty(),
                "{:?} prints nothing",
                row.help
            );
        }
    }

    /// One key, one meaning. Two rows claiming the same code would make the
    /// handlers' order decide what a press does, and one of the card rows lie.
    #[test]
    fn no_key_is_bound_twice() {
        let mut seen = Vec::new();
        for row in ROWS {
            for (code, _) in row.keys {
                assert!(!seen.contains(code), "{code:?} appears twice");
                seen.push(*code);
            }
        }
    }

    /// Every action in the vocabulary has exactly one home. A new `Action`
    /// added to the enum without a row would compile and then never fire.
    #[test]
    fn every_action_has_one_row() {
        let all = [
            Action::Play,
            Action::StepBack,
            Action::StepForward,
            Action::Faster,
            Action::Slower,
            Action::Restart,
            Action::Gallery,
            Action::Example,
            Action::Lang,
            Action::Handout,
            Action::Help,
            Action::Hide,
            Action::Fullscreen,
            Action::Shot,
            Action::Close,
        ];
        for action in all {
            let keys = ROWS
                .iter()
                .flat_map(|row| row.keys)
                .filter(|(_, bound)| *bound == action)
                .count();
            assert_eq!(keys, 1, "{action:?} sits on {keys} keys");
        }
    }

    /// The card and the handlers read the same table, so a press that fires
    /// here is a press the card promised.
    #[test]
    fn a_bound_key_reaches_its_action() {
        for row in ROWS {
            for (code, action) in row.keys {
                let mut keys = ButtonInput::<KeyCode>::default();
                keys.press(*code);
                assert!(pressed(&keys, *action), "{code:?} does not fire {action:?}");
                let other = if *action == Action::Play {
                    Action::Restart
                } else {
                    Action::Play
                };
                assert!(!pressed(&keys, other), "{code:?} fires {other:?} as well");
            }
        }
    }

    /// Order is the reading order of the card: the bar's button, play, step,
    /// speed, restart, then the toggles, with the system keys at the end.
    #[test]
    fn the_rows_keep_the_card_order() {
        assert!(ROWS[0].gesture.is_some(), "the bar's button comes first");
        assert_eq!(ROWS[1].caps(&loc()), "Space");
        assert_eq!(ROWS[2].caps(&loc()), "← / →");
        assert_eq!(ROWS[ROWS.len() - 1].caps(&loc()), "Esc");
    }

    /// One gesture row, and it is the bar's: the card is read on every screen,
    /// so a gesture that only one screen answers to would lie on the other
    /// eighteen. The wheel's click is taught by the codon handout instead.
    #[test]
    fn the_only_gesture_row_is_the_bars_button() {
        let gestures: Vec<_> = ROWS.iter().filter_map(|row| row.gesture).collect();
        assert_eq!(gestures, [Key::HelpKnobName]);
    }
}
