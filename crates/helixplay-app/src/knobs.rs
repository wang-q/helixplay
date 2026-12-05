//! Scene knobs in the statistics panel.
//!
//! Every scene that lets the reader change something — the alignment mode, the
//! seed length, the number of centres — used to spell that out as a key of its
//! own, which meant a shortcut that did nothing on seventeen other screens and
//! a help card that promised keys the current screen did not honour. The dials
//! now live where they can be read: one labelled button per dial, in the panel
//! that holds the numbers they move.
//!
//! They sat in the transport pill once, at the foot of the screen. That put the
//! one live control as far as possible from the reading it changes, and on a
//! still screen — where the pill holds nothing else — left a lone capsule
//! floating under the sentence. Then they moved into the panel, but to the
//! bottom of it, under the numbers, where the last button of a stack of
//! readings reads as one more reading. A dial is neither: it is the one thing
//! on this screen the reader may move. So it goes on its own line straight
//! under the title, ruled off from the numbers below it — the title says what
//! the screen is, the dials say what you may change about it, and only then do
//! the readings start.
//!
//! Two kinds of dial: a **step** button, pressed to move to the next value in a
//! table, and a **range** dial, which draws a hairline under its value and is
//! dragged. The range kind exists because a table of three depths cannot show
//! what a continuous depth does; the same gesture also lets the reader hunt for
//! the number where a shape appears. Which kind a dial is comes from the knob
//! itself ([`Knob::fill`]); the mapping back from a drag position to a value
//! belongs to the scene ([`Driver::slide`](crate::scene::Driver::slide)).
//!
//! `MAX` is a hard ceiling because the panel is laid out once: it went from two
//! to three when the spectrum screen asked for depth, error rate and repeats.
//! A fourth dial needs a second column, not four narrower buttons.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::gallery::GalleryState;
use crate::hud::{HandoutOpen, HelpOpen};
use crate::loc::Loc;
use crate::playback::Playback;
use crate::scene::Demo;
use crate::theme;

/// Most knobs any one scene may declare. Checked by a test in `scene`.
pub const MAX: usize = 3;

/// Fill behind a button at rest, over the panel's glass. A little more than a
/// pill's, because this fill is the only thing that says "a control, not a
/// reading" now that the button sits among the readings.
const REST_FILL: f32 = 0.12;
/// Fill while the pointer is on it.
const HOVER_FILL: f32 = 0.22;
/// Fill while the button is held down.
const PRESS_FILL: f32 = 0.30;

/// One button slot. Two exist; a scene with fewer leaves the rest hidden.
#[derive(Component)]
pub struct KnobSlot(pub usize);

/// The label half of a button: what the dial sets.
#[derive(Component)]
pub struct KnobLabel(pub usize);

/// The value half of a button: where the dial stands now.
#[derive(Component)]
pub struct KnobValue(pub usize);

/// The hairline under a range dial: the whole track.
#[derive(Component)]
pub struct KnobTrack(pub usize);

/// The filled part of that hairline: where the dial stands in its range.
#[derive(Component)]
pub struct KnobFill(pub usize);

/// The colour of the rule between the handles and the readings below them.
const SEPARATOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.16);

/// The stack of dials: one button per knob, then a rule.
#[derive(Component)]
pub struct KnobStack;

/// Adds the dials to the statistics panel.
///
/// One column straight under the title, right-aligned with the text above and
/// below it, ruled off from the numbers that follow. Called from the HUD's node
/// tree, so the dials inherit the panel's glass and travel with it. The whole
/// stack starts hidden: a scene without knobs keeps the panel it had, rule and
/// all.
pub fn spawn(panel: &mut ChildSpawnerCommands, font: &Handle<Font>) {
    panel
        .spawn((
            KnobStack,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                // Six, not two: three dials stacked two pixels apart read as
                // one striped block, and the hand needs to see where one
                // control ends and the next begins.
                row_gap: px(6.0),
                // The rule goes *below* the dials, not above them: they sit
                // straight under the title now, and the title block already
                // draws its own rule. What the line has to separate is the
                // handles from the readings they move, below.
                margin: UiRect::bottom(px(8.0)),
                padding: UiRect::bottom(px(8.0)),
                border: UiRect::bottom(px(1.0)),
                display: Display::None,
                ..default()
            },
            BorderColor::all(SEPARATOR),
        ))
        .with_children(|stack| {
            for index in 0..MAX {
                stack
                    .spawn((
                        KnobSlot(index),
                        RelativeCursorPosition::default(),
                        Node {
                            height: px(26.0),
                            padding: UiRect::horizontal(px(10.0)),
                            column_gap: px(6.0),
                            justify_content: JustifyContent::End,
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
                                font_size: 12.5.into(),
                                ..default()
                            },
                            TextColor(theme::TEXT_DIM),
                        ));
                        // The same separator the statistics use: "库大小 · 3 Gb"
                        // reads as a label and a value, "库大小 3 Gb" reads as
                        // one phrase.
                        slot.spawn((
                            Text::new("·"),
                            TextFont {
                                font: font.clone().into(),
                                font_size: 12.5.into(),
                                ..default()
                            },
                            TextColor(theme::TEXT_DIM),
                        ));
                        slot.spawn((
                            KnobValue(index),
                            Text::new(""),
                            TextFont {
                                font: font.clone().into(),
                                font_size: 13.5.into(),
                                ..default()
                            },
                            TextColor(theme::ACCENT),
                        ));
                        // The range dial's track, hung under the text so a step
                        // button's layout does not change by a pixel. Absolute,
                        // so it costs the slot no height; hidden until a range
                        // dial takes the slot.
                        slot.spawn((
                            KnobTrack(index),
                            Node {
                                position_type: PositionType::Absolute,
                                left: px(10.0),
                                right: px(10.0),
                                bottom: px(3.0),
                                height: px(2.0),
                                border_radius: BorderRadius::all(px(1.0)),
                                display: Display::None,
                                ..default()
                            },
                            BackgroundColor(theme::TRACK),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                KnobFill(index),
                                Node {
                                    width: percent(0.0),
                                    height: percent(100.0),
                                    border_radius: BorderRadius::all(px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(theme::ACCENT),
                            ));
                        });
                    });
            }
        });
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
/// Slot query for the tint: the slot's own box and its fill colour.
type SlotBoxes<'w, 's> = Query<
    'w,
    's,
    (
        &'static KnobSlot,
        &'static RelativeCursorPosition,
        &'static mut Node,
        &'static mut BackgroundColor,
    ),
    (Without<KnobStack>, Without<KnobTrack>, Without<KnobFill>),
>;

/// Rail query: one hairline per range dial.
type Tracks<'w, 's> = Query<
    'w,
    's,
    (&'static KnobTrack, &'static mut Node),
    (Without<KnobStack>, Without<KnobSlot>, Without<KnobFill>),
>;

/// Fill query: the lit part of a rail.
type Fills<'w, 's> = Query<
    'w,
    's,
    (&'static KnobFill, &'static mut Node),
    (Without<KnobStack>, Without<KnobSlot>, Without<KnobTrack>),
>;

/// The stack of dials, shown or hidden as a whole.
type Stack<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<KnobStack>,
        Without<KnobSlot>,
        Without<KnobTrack>,
        Without<KnobFill>,
    ),
>;

#[allow(clippy::too_many_arguments)]
pub fn sync(
    demo: Res<Demo>,
    loc: Res<Loc>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut slots: SlotBoxes,
    mut labels: Query<(&KnobLabel, &mut Text, &mut TextColor), Without<KnobValue>>,
    mut values: Query<(&KnobValue, &mut Text, &mut TextColor), Without<KnobLabel>>,
    mut tracks: Tracks,
    mut fills: Fills,
    mut stack: Stack,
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
    for mut node in &mut stack {
        if node.display != shown {
            node.display = shown;
        }
    }

    // The hairline only exists for range dials: a step button's slot keeps the
    // height it always had, because the track is absolute and hidden.
    for (slot, mut node) in &mut tracks {
        let range = knobs.get(slot.0).is_some_and(|knob| knob.fill.is_some());
        let want = if range { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }
    for (slot, mut node) in &mut fills {
        let Some(fraction) = knobs.get(slot.0).and_then(|knob| knob.fill) else {
            continue;
        };
        let want = percent(fraction * 100.0);
        if node.width != want {
            node.width = want;
        }
    }
}

/// Turns a press on a button into the scene's own change, and a drag on a range
/// dial into a new value.
///
/// A step button rewinds the replay: the point of pressing one is to see the new
/// setting from the beginning, and a trace read halfway through belongs to the
/// old setting. A range dial does the opposite — it is dragged while the reader
/// watches one shape change, so the cursor stays where it is (clamped) and only
/// a cursor that was already on the last state follows the new end. Cards and
/// the gallery own the pointer while they are open.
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
    if help.0 || handout.0 || gallery.open {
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
    match knob.fill {
        Some(_) => {
            // Drag, not click: every frame the pointer is down and inside the
            // slot, the value follows it. Leaving the slot keeps the last value
            // rather than snapping back, so a wide gesture still works.
            if !mouse.pressed(MouseButton::Left) {
                return;
            }
            let Some(amount) = fraction_at(&slots, index) else {
                return;
            };
            let was_at_end = playback.tick() + 1 >= demo.timeline_len();
            demo.slide(index, amount);
            let len = demo.timeline_len();
            let keep = if was_at_end { len } else { playback.tick() };
            playback.jump_to(keep, len);
        }
        None => {
            if !mouse.just_released(MouseButton::Left) {
                return;
            }
            demo.turn(index);
            playback.restart();
        }
    }
}

/// Where the pointer sits across the slot at `index`, `0` at the left edge and
/// `1` at the right. `None` when the pointer has left the slot.
fn fraction_at(slots: &Slots, index: usize) -> Option<f32> {
    let (_, cursor, _) = slots.iter().find(|(slot, ..)| slot.0 == index)?;
    let normalized = cursor.normalized?;
    Some((normalized.x + 0.5).clamp(0.0, 1.0))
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
        bar_app_on("align", over, display, None)
    }

    /// The same, on a scene that has range dials, with the pointer held at
    /// `across` of the way over the slot.
    fn dial_app(across: f32) -> App {
        bar_app_on("spectrum", Some(0), Display::Flex, Some(across))
    }

    fn bar_app_on(
        scene: &str,
        over: Option<usize>,
        display: Display,
        across: Option<f32>,
    ) -> App {
        let mut app = App::new();
        app.insert_resource(Demo::new(&Options {
            scene: Some(scene.to_owned()),
            ..Default::default()
        }))
        .insert_resource(Loc::default())
        .insert_resource(HelpOpen(false))
        .insert_resource(HandoutOpen(false))
        .insert_resource(GalleryState::opened(
            false,
            if scene == "spectrum" {
                Scene::Spectrum
            } else {
                Scene::Align
            },
        ))
        .insert_resource(Playback::default())
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, input);
        for index in 0..MAX {
            app.world_mut().spawn((
                KnobSlot(index),
                RelativeCursorPosition {
                    cursor_over: over == Some(index),
                    normalized: across.map(|t| Vec2::new(t - 0.5, 0.0)),
                },
                Node {
                    display,
                    ..default()
                },
            ));
        }
        app
    }

    /// Holds the left button down without releasing it, as a drag does.
    fn press(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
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

    /// A drag moves the value under the hand, redraws, and leaves the replay
    /// where it was: a dial is read on a finished picture, so rewinding would
    /// empty the plot the reader is watching.
    ///
    /// The only range dials in the app are on the spectrum, which is a still
    /// picture — one state, so there is no cursor to move and none to lose.
    #[test]
    fn dragging_a_dial_moves_it_and_leaves_the_cursor_alone() {
        let mut app = dial_app(1.0);
        let demo = app.world().resource::<Demo>();
        assert_eq!(demo.timeline_len(), 1, "the spectrum grew a timeline");

        press(&mut app);

        assert_eq!(values(&app)[0], "45×", "the drag did not reach the dial");
        assert_eq!(
            app.world().resource::<Demo>().timeline_len(),
            1,
            "a drag must not start a replay"
        );
        assert_eq!(
            app.world().resource::<Playback>().tick(),
            0,
            "a drag must not move the cursor"
        );
        assert!(
            !app.world().resource::<Playback>().playing,
            "a drag must not start playing"
        );
    }

    /// The left end of the track is the low end of the range, and letting go is
    /// not a press: a dial that stepped on release would jump back.
    #[test]
    fn the_left_end_is_the_low_end_and_release_changes_nothing() {
        let mut app = dial_app(0.0);
        press(&mut app);
        assert_eq!(values(&app)[0], "10×");
        {
            let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
            mouse.release(MouseButton::Left);
        }
        app.update();
        assert_eq!(values(&app)[0], "10×");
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
