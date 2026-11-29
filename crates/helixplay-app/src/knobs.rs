//! Scene knobs in the transport bar.
//!
//! Every scene that lets the reader change something — the alignment mode, the
//! seed length, the number of centres — used to spell that out as a key of its
//! own, which meant a shortcut that did nothing on seventeen other screens and
//! a help card that promised keys the current screen did not honour. The dials
//! now live where they can be read: one labelled button per dial, in the bar
//! that already holds the phase, the progress and the speed.
//!
//! Which buttons exist comes from [`Driver::knobs`](crate::scene::Driver::knobs);
//! this module owns the two slots, the hover tint and the click. `MAX` is a hard
//! ceiling because the bar is laid out for the widest scene (`align`: mode and
//! price list); a scene that needs a third button gets a second row, not three
//! narrower buttons.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::gallery::GalleryState;
use crate::hud::{HandoutOpen, HelpOpen};
use crate::loc::Loc;
use crate::playback::Playback;
use crate::scene::Demo;
use crate::theme;

/// Most knobs any one scene may declare. Checked by a test in `scene`.
pub const MAX: usize = 2;

/// Fill behind a button at rest, over the glass pill.
const REST_FILL: f32 = 0.06;
/// Fill while the pointer is on it.
const HOVER_FILL: f32 = 0.14;
/// Fill while the button is held down.
const PRESS_FILL: f32 = 0.20;

/// One button slot. Two exist; a scene with fewer leaves the rest hidden.
#[derive(Component)]
pub struct KnobSlot(pub usize);

/// The label half of a button: what the dial sets.
#[derive(Component)]
pub struct KnobLabel(pub usize);

/// The value half of a button: where the dial stands now.
#[derive(Component)]
pub struct KnobValue(pub usize);

/// The hairline between the transport and the scene's own buttons.
#[derive(Component)]
pub struct KnobDivider;

/// Adds the divider and the button slots to the transport pill.
///
/// Called from the HUD's node tree, so the buttons inherit the pill's glass and
/// travel with it. Everything starts hidden: a scene without knobs keeps the
/// bar it had.
pub fn spawn(bar: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    bar.spawn((
        KnobDivider,
        Node {
            width: px(1.0),
            height: px(20.0),
            display: Display::None,
            ..default()
        },
        BackgroundColor(theme::GLASS_BORDER),
    ));
    for index in 0..MAX {
        bar.spawn((
            KnobSlot(index),
            RelativeCursorPosition::default(),
            Node {
                height: px(26.0),
                padding: UiRect::horizontal(px(10.0)),
                column_gap: px(6.0),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(8.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|slot| {
            slot.spawn((
                KnobLabel(index),
                Text::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: 11.5.into(),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ));
            // The same separator the phase and the speed use: "模式 · 全局比对"
            // reads as a label and a value, "模式 全局比对" reads as one phrase.
            slot.spawn((
                Text::new("·"),
                TextFont {
                    font: font.clone().into(),
                    font_size: 11.5.into(),
                    ..default()
                },
                TextColor(theme::TEXT_DIM),
            ));
            slot.spawn((
                KnobValue(index),
                Text::new(""),
                TextFont {
                    font: font.clone().into(),
                    font_size: 12.5.into(),
                    ..default()
                },
                TextColor(theme::ACCENT),
            ));
        });
    }
}

/// Slot query: the hover test and the two pieces the tint needs. Public so the
/// wheel can ask whether a click belongs to the bar instead of to it.
pub type Slots<'w, 's> = Query<
    'w,
    's,
    (
        &'static KnobSlot,
        &'static RelativeCursorPosition,
        &'static Node,
    ),
>;

/// The button under the pointer, if any.
///
/// A hidden slot is never under the pointer even while the layout still holds
/// its old rectangle, so a scene change cannot leave an invisible button live
/// for one frame.
fn hovered(slots: &Slots) -> Option<usize> {
    slots.iter().find_map(|(slot, cursor, node)| {
        let laid_out = node.display != Display::None;
        (laid_out && cursor.cursor_over()).then_some(slot.0)
    })
}

/// True while the pointer sits on a scene button.
///
/// The wheel scene clicks whatever is under the cursor, so it asks this before
/// treating a press as a codon.
pub fn over_button(slots: &Slots) -> bool {
    hovered(slots).is_some()
}

/// Writes the open scene's knobs onto the slots.
///
/// Reads the list every frame: the value is the scene's state, and the state
/// changes from the button, from `E`, or from a rebuild — there is nothing to
/// cache without risking a label that lags its dial.
pub fn sync(
    demo: Res<Demo>,
    loc: Res<Loc>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut slots: Query<
        (
            &KnobSlot,
            &RelativeCursorPosition,
            &mut Node,
            &mut BackgroundColor,
        ),
        Without<KnobDivider>,
    >,
    mut labels: Query<(&KnobLabel, &mut Text, &mut TextColor), Without<KnobValue>>,
    mut values: Query<(&KnobValue, &mut Text, &mut TextColor), Without<KnobLabel>>,
    mut divider: Query<&mut Node, (With<KnobDivider>, Without<KnobSlot>)>,
) {
    let knobs = demo.knobs(loc.lang);
    // Read the hover first: the loop below takes the slots mutably, and the
    // tint of every button depends on which one the pointer is on.
    let over_at = slots.iter().find_map(|(slot, cursor, node, _)| {
        (node.display != Display::None && cursor.cursor_over()).then_some(slot.0)
    });

    for (slot, _cursor, mut node, mut background) in &mut slots {
        let Some(knob) = knobs.get(slot.0) else {
            if node.display != Display::None {
                node.display = Display::None;
            }
            continue;
        };
        if node.display != Display::Flex {
            node.display = Display::Flex;
        }
        let over = over_at == Some(slot.0);
        let fill = if !knob.live {
            REST_FILL * 0.5
        } else if over && mouse.pressed(MouseButton::Left) {
            PRESS_FILL
        } else if over {
            HOVER_FILL
        } else {
            REST_FILL
        };
        let want = Color::srgba(1.0, 1.0, 1.0, fill);
        if background.0 != want {
            background.0 = want;
        }
    }

    for (slot, mut text, mut color) in &mut labels {
        let wanted = knobs
            .get(slot.0)
            .map_or("", |knob| knob.label.get(loc.lang));
        if text.0 != wanted {
            text.0 = wanted.to_owned();
        }
        let tone = theme::TEXT_DIM;
        if color.0 != tone {
            color.0 = tone;
        }
    }

    for (slot, mut text, mut color) in &mut values {
        let Some(knob) = knobs.get(slot.0) else {
            if !text.0.is_empty() {
                text.0.clear();
            }
            continue;
        };
        if text.0 != knob.value {
            text.0.clone_from(&knob.value);
        }
        // A greyed value is the whole difference between "press me" and "there
        // is nothing to change here".
        let tone = if knob.live {
            theme::ACCENT
        } else {
            theme::TEXT_DIM
        };
        if color.0 != tone {
            color.0 = tone;
        }
    }

    let shown = if knobs.is_empty() {
        Display::None
    } else {
        Display::Flex
    };
    for mut node in &mut divider {
        if node.display != shown {
            node.display = shown;
        }
    }
}

/// Turns a click on a button into the scene's own change.
///
/// Every knob rewinds the replay: the point of pressing one is to see the new
/// setting from the beginning, and a trace read halfway through belongs to the
/// old setting. Cards and the gallery own the click while they are open.
#[allow(clippy::too_many_arguments)]
pub fn input(
    mouse: Res<ButtonInput<MouseButton>>,
    loc: Res<Loc>,
    help: Res<HelpOpen>,
    handout: Res<HandoutOpen>,
    gallery: Res<GalleryState>,
    slots: Slots,
    mut demo: ResMut<Demo>,
    mut playback: ResMut<Playback>,
) {
    if help.0 || handout.0 || gallery.open || !mouse.just_released(MouseButton::Left) {
        return;
    }
    let Some(index) = hovered(&slots) else {
        return;
    };
    let knobs = demo.knobs(loc.lang);
    let Some(knob) = knobs.get(index) else {
        return;
    };
    if !knob.live {
        return;
    }
    demo.turn(index);
    playback.restart();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Options;
    use crate::loc::Lang;
    use crate::scene::Scene;

    /// A bare app with the bar's slots and the resources `input` reads. No
    /// renderer, no window: the click path is the part that cannot be checked
    /// by taking a picture, so it is checked here instead.
    fn bar_app(over: Option<usize>, display: Display) -> App {
        let mut app = App::new();
        app.insert_resource(Demo::new(&Options {
            scene: Some("align".to_owned()),
            ..Default::default()
        }))
        .insert_resource(Loc::default())
        .insert_resource(HelpOpen(false))
        .insert_resource(HandoutOpen(false))
        .insert_resource(GalleryState::opened(false, Scene::Align))
        .insert_resource(Playback::default())
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, input);
        for index in 0..MAX {
            app.world_mut().spawn((
                KnobSlot(index),
                RelativeCursorPosition {
                    cursor_over: over == Some(index),
                    normalized: None,
                },
                Node {
                    display,
                    ..default()
                },
            ));
        }
        app
    }

    fn click(app: &mut App) {
        {
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(MouseButton::Left);
            mouse.release(MouseButton::Left);
        }
        app.update();
    }

    fn values(app: &App) -> Vec<String> {
        app.world()
            .resource::<Demo>()
            .knobs(Lang::Zh)
            .into_iter()
            .map(|knob| knob.value)
            .collect()
    }

    /// Pressing the first button changes the dial and rewinds the replay: a
    /// trace read halfway through belongs to the old setting.
    #[test]
    fn a_click_on_the_first_button_turns_the_dial() {
        let mut app = bar_app(Some(0), Display::Flex);
        let demo = app.world().resource::<Demo>();
        let len = demo.timeline_len();
        app.world_mut()
            .resource_mut::<Playback>()
            .jump_to(len / 2, len);

        click(&mut app);

        assert_eq!(values(&app), ["前缀比对", "逐格"]);
        assert_eq!(app.world().resource::<Playback>().tick(), 0, "no rewind");
    }

    /// The second button is the gap price list. Before the bar, `A` did this on
    /// every screen and was ignored on sixteen of them.
    #[test]
    fn the_second_button_walks_the_price_lists() {
        let mut app = bar_app(Some(1), Display::Flex);
        click(&mut app);
        assert_eq!(values(&app), ["全局比对", "开 3 续 1"]);
    }

    /// A slot the scene has no knob for is hidden; its old rectangle must not
    /// swallow a click meant for the drawing behind it.
    #[test]
    fn a_hidden_slot_does_nothing() {
        let mut app = bar_app(Some(1), Display::None);
        click(&mut app);
        assert_eq!(values(&app), ["全局比对", "逐格"]);
    }

    /// Reading the handout means the bar is under a card, so a click there is
    /// a click on the card, not on a dial.
    #[test]
    fn an_open_card_owns_the_click() {
        let mut app = bar_app(Some(0), Display::Flex);
        app.world_mut().resource_mut::<HandoutOpen>().0 = true;
        click(&mut app);
        assert_eq!(values(&app), ["全局比对", "逐格"]);
    }
}
