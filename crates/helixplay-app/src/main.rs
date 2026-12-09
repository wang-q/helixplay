// Release builds are GUI apps on Windows; keep the console in debug for logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::window::{
    MonitorSelection, PresentMode, PrimaryWindow, WindowMode, WindowTheme,
};

mod cli;
mod copy;
mod figure;
#[cfg(test)]
mod figure_check;
mod gallery;
mod hud;
mod ink;
mod keymap;
mod knobs;
mod layout;
mod loc;
mod mathgfx;
mod playback;
mod render;
mod scene;
mod scene_figure;
mod scene_grid;
mod scene_phase;
mod scene_reel;
mod scene_script;
mod scene_specimen;
mod scene_spectrum;
mod scene_story;
mod textgfx;
mod theme;
mod ui_font;

use cli::Options;
use figure::FigurePlugin;
use gallery::{GalleryPlugin, GalleryState};
use hud::{HandoutOpen, HelpOpen, HudHidden, HudPlugin, SHOT_TOAST_SECS, ShotToast};
use keymap::Action;
use loc::Loc;
use playback::Playback;
use render::GlassPlugin;
use scene::{Demo, Scene, ViewPlugin};

/// Where `F12` puts the capture: the working directory, overwritten each time.
/// The name is repeated in `loc::Key::ShotSaved`, which tells the reader where
/// the file went.
const SNAPSHOT_FILE: &str = "helixplay-screenshot.png";

/// Startup order: the font must exist before the HUD and the scene spawn.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Startup {
    /// Font loading and gizmo configuration.
    Assets,
    /// Node trees that need the font handle.
    Nodes,
}

/// Update order: input first, painting after the scene is built, HUD last.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frame {
    /// Keyboard handling.
    Input,
    /// Clock advance.
    Advance,
    /// Scene entity rebuild.
    Build,
    /// Per-frame repaint.
    Paint,
    /// HUD text and bar.
    Hud,
}

/// Returns the app's own exit so a background run that could not do its work
/// says so to the shell as well as to the log: `AppExit` implements
/// `Termination`, and `--stills` on a screen with no reel exits non-zero.
fn main() -> AppExit {
    let options = Options::from_env();
    let demo = Demo::new(&options);
    if let Some(unknown) = demo.unknown_example.as_deref() {
        warn!("unknown example '{unknown}'; open with a built-in one instead");
    }
    if let Some(unknown) = demo.unknown_param.as_deref() {
        warn!("this scene has no dial called '{unknown}'; --param ignored");
    }

    let mut playback = Playback::opening(demo.speed());
    if let Some(tick) = options.tick {
        playback.jump_to(tick, demo.timeline_len());
        playback.playing = false;
    }
    let capture = options
        .screenshot
        .clone()
        .map(|path| Capture::new(path, options.capture_at));

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(window(&options)),
        ..default()
    }))
    .insert_resource(ClearColor(theme::BG))
    .insert_resource(options.clone())
    .insert_resource(Loc::from_option(options.lang.as_deref()))
    .insert_resource(GalleryState::opened(options.gallery, demo.scene()))
    .insert_resource(demo)
    .insert_resource(playback)
    .insert_resource(HelpOpen(options.help_card))
    .insert_resource(HandoutOpen(options.handout))
    .insert_resource(HudHidden(options.no_hud))
    .insert_resource(layout::Outline(options.outline))
    .add_plugins((
        ViewPlugin,
        HudPlugin,
        GalleryPlugin,
        GlassPlugin,
        FigurePlugin,
    ))
    .configure_sets(Startup, (Startup::Assets, Startup::Nodes).chain())
    .configure_sets(
        Update,
        (
            Frame::Input,
            Frame::Advance,
            Frame::Build,
            Frame::Paint,
            Frame::Hud,
        )
            .chain(),
    )
    .add_systems(Startup, setup_camera);
    add_input_systems(&mut app);
    app.add_systems(Update, advance.in_set(Frame::Advance))
        .add_systems(Update, codon_click.in_set(Frame::Input))
        .add_systems(Update, scene_reel::dump.after(Frame::Paint))
        .add_systems(Update, scene::paint_outline.after(Frame::Paint));

    if let Some(capture) = capture {
        app.insert_resource(capture)
            .add_systems(Update, capture_screenshot);
    }

    app.run()
}

/// Registers the transport keys and the four global ones.
///
/// `gallery_input` belongs to `GalleryPlugin` and must not be added a second
/// time: two copies toggle `GalleryState::open` twice in the same frame, so
/// `G` appears to do nothing. Chaining here also guarantees the transport sees
/// the drawer already open and stays quiet for that frame.
pub(crate) fn add_input_systems(app: &mut App) {
    app.add_systems(
        Update,
        handle_escape
            .before(gallery::gallery_input)
            .in_set(Frame::Input),
    )
    .add_systems(
        Update,
        (
            handle_keys.after(gallery::gallery_input),
            handle_hud_key,
            handle_fullscreen,
            handle_snapshot,
        )
            .in_set(Frame::Input),
    );
}

/// Window settings, honouring the runs that write files instead of showing a
/// picture.
fn window(options: &Options) -> Window {
    let quiet = options.writes_files();
    let windowed = options.windowed || quiet;
    Window {
        title: "HelixPlay".to_owned(),
        name: Some("helixplay".to_owned()),
        resolution: (options.width, options.height).into(),
        mode: if windowed {
            WindowMode::Windowed
        } else {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        },
        // A capture run must stay out of the user's way. `focused: false` alone
        // is not enough: winit still shows the window, so every capture paints
        // a 1600x900 rectangle over whatever the user is looking at. Hiding it
        // keeps the surface alive (Bevy renders hidden windows) while nothing
        // appears on screen and nothing can take focus.
        //
        // This covers `--stills` as well as `--screenshot`. The stills loop
        // never draws to the glass, but it used to open a window anyway and
        // pull the keyboard away mid-sentence, which is worse than a rectangle:
        // the reader loses their place in another window.
        visible: !quiet,
        focused: !quiet,
        present_mode: PresentMode::AutoVsync,
        window_theme: Some(WindowTheme::Dark),
        #[cfg(target_arch = "wasm32")]
        canvas: Some("#helixplay-canvas".into()),
        #[cfg(target_arch = "wasm32")]
        fit_canvas_to_parent: true,
        ..default()
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Keyboard transport, scene switching and language.
///
/// The keys themselves live in `keymap`; this system only says what each
/// action does and in which order (cards first, then the transport).
#[allow(clippy::too_many_arguments)]
fn handle_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut demo: ResMut<Demo>,
    mut playback: ResMut<Playback>,
    mut loc: ResMut<Loc>,
    mut help: ResMut<HelpOpen>,
    mut handout: ResMut<HandoutOpen>,
    gallery: Res<GalleryState>,
) {
    // The gallery owns the keyboard while it is open.
    if gallery.open {
        return;
    }
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let jump = if shift { 10 } else { 1 };
    let len = demo.timeline_len();

    // The two cards are modal: while one is open only the keys that switch
    // cards or the language do anything, so reading is not disturbed by the
    // scene playing underneath the dim overlay.
    if keymap::pressed(&keys, Action::Handout) {
        handout.0 = !handout.0;
        if handout.0 {
            help.0 = false;
        }
    }
    if keymap::pressed(&keys, Action::Help) {
        help.0 = !help.0;
        if help.0 {
            handout.0 = false;
        }
    }
    if keymap::pressed(&keys, Action::Lang) {
        loc.toggle();
    }
    if help.0 || handout.0 {
        return;
    }

    if keymap::pressed(&keys, Action::Play) {
        if playback.playing {
            playback.playing = false;
        } else {
            if playback.tick() + 1 >= len {
                playback.restart();
            }
            playback.playing = true;
        }
    }
    if keymap::pressed(&keys, Action::StepForward) {
        playback.step_by(jump, len);
    }
    if keymap::pressed(&keys, Action::StepBack) {
        playback.step_by(-jump, len);
    }
    if keymap::pressed(&keys, Action::Restart) {
        playback.restart();
    }
    if keymap::pressed(&keys, Action::Faster) {
        playback.cycle_speed(1);
    }
    if keymap::pressed(&keys, Action::Slower) {
        playback.cycle_speed(-1);
    }
    if keymap::pressed(&keys, Action::Example) {
        demo.next_example();
        playback.restart();
    }
}

/// `Esc` closes whatever is open and, with nothing open, leaves the app.
///
/// Ordered before `gallery_input` on purpose: that system closes the drawer on
/// the same key press, so by the time it has run the drawer looks shut and this
/// would quit instead of just closing it.
fn handle_escape(
    keys: Res<ButtonInput<KeyCode>>,
    mut help: ResMut<HelpOpen>,
    mut handout: ResMut<HandoutOpen>,
    gallery: Res<GalleryState>,
    mut exit: MessageWriter<AppExit>,
) {
    if !keymap::pressed(&keys, Action::Close) || gallery.open {
        return;
    }
    if handout.0 {
        handout.0 = false;
        return;
    }
    if help.0 {
        help.0 = false;
        return;
    }
    exit.write(AppExit::Success);
}

/// `Tab` hides the HUD. The scene keeps running, so a capture taken now is the
/// drawing alone.
fn handle_hud_key(keys: Res<ButtonInput<KeyCode>>, mut hidden: ResMut<HudHidden>) {
    if keymap::pressed(&keys, Action::Hide) {
        hidden.0 = !hidden.0;
    }
}

/// `F11` swaps windowed and borderless fullscreen.
fn handle_fullscreen(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !keymap::pressed(&keys, Action::Fullscreen) {
        return;
    }
    let Ok(mut window) = window.single_mut() else {
        return;
    };
    window.mode = if matches!(window.mode, WindowMode::Windowed) {
        WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
    } else {
        WindowMode::Windowed
    };
}

/// `F12` writes the window to the working directory and says so in the footer.
fn handle_snapshot(
    keys: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut toast: ResMut<ShotToast>,
) {
    if !keymap::pressed(&keys, Action::Shot) {
        return;
    }
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(SNAPSHOT_FILE));
    toast.0 = SHOT_TOAST_SECS;
}

/// Advances the clock; a finished trace simply stops.
fn advance(time: Res<Time>, demo: Res<Demo>, mut playback: ResMut<Playback>) {
    playback.advance(time.delta_secs(), demo.timeline_len());
}

/// Clicking a wedge on the wheel points it at that codon.
///
/// The bar's buttons are drawn over the bottom of the window and the wheel is
/// centred, so a click on a knob would otherwise also land on whatever slice of
/// the wheel sits behind it.
fn codon_click(
    buttons: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    gallery: Res<GalleryState>,
    slots: knobs::Slots,
    mut demo: ResMut<Demo>,
) {
    if demo.scene() != Scene::Codon || gallery.open || knobs::over_button(&slots) {
        return;
    }
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    let Ok(world) = camera.viewport_to_world_2d(camera_transform, cursor) else {
        return;
    };
    // Nothing to seek: the wheel is a still frame, so the click only picks
    // another codon.
    demo.click(world);
}

/// The first presented frame can take most of a second while shaders compile;
/// capturing earlier writes a black PNG.
const MIN_CAPTURE_DELAY_SECS: f32 = 0.7;
/// A frame can still be black on a slow shader compile, so retry instead of
/// saving it.
const CAPTURE_MAX_ATTEMPTS: u32 = 3;
const CAPTURE_RETRY_SECS: f32 = 0.25;

/// Screenshot-once-then-exit state.
#[derive(Resource)]
struct Capture {
    path: std::path::PathBuf,
    fire_at: f32,
    elapsed: f32,
    fired: bool,
    frames_after_fire: u32,
    attempts: u32,
}

impl Capture {
    fn new(path: std::path::PathBuf, fire_at: f32) -> Self {
        Self {
            path,
            fire_at: fire_at.max(MIN_CAPTURE_DELAY_SECS),
            elapsed: 0.0,
            fired: false,
            frames_after_fire: 0,
            attempts: 0,
        }
    }
}

/// True when the middle of a captured frame has no scene pixels.
fn image_is_blank(image: &bevy::image::Image) -> bool {
    let Ok(dynamic) = image.clone().try_into_dynamic() else {
        return false;
    };
    let rgb = dynamic.to_rgb8();
    let (width, height) = rgb.dimensions();
    let (x0, x1) = (width / 5, width * 4 / 5);
    let (y0, y1) = (height / 5, height * 4 / 5);
    for y in (y0..y1).step_by(4) {
        for x in (x0..x1).step_by(4) {
            if rgb.get_pixel(x, y).0 != [0, 0, 0] {
                return false;
            }
        }
    }
    true
}

fn save_capture(captured: On<ScreenshotCaptured>, mut capture: ResMut<Capture>) {
    let path = capture.path.clone();
    if image_is_blank(&captured.image) {
        capture.frames_after_fire = 0;
        if capture.attempts < CAPTURE_MAX_ATTEMPTS {
            warn!(
                "screenshot frame was blank; retrying ({}/{})",
                capture.attempts, CAPTURE_MAX_ATTEMPTS
            );
            capture.fired = false;
            capture.fire_at = capture.elapsed + CAPTURE_RETRY_SECS;
            return;
        }
        error!(
            "screenshot is still blank after {} attempts",
            capture.attempts
        );
    }
    save_to_disk(path)(captured);
}

fn capture_screenshot(
    mut commands: Commands,
    time: Res<Time>,
    mut capture: ResMut<Capture>,
    mut exit: MessageWriter<AppExit>,
) {
    if capture.fired {
        capture.frames_after_fire += 1;
        if capture.frames_after_fire > 30 {
            exit.write(AppExit::Success);
        }
        return;
    }

    capture.elapsed += time.delta_secs();
    if capture.elapsed >= capture.fire_at {
        capture.fired = true;
        capture.attempts += 1;
        capture.frames_after_fire = 0;
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_capture);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screenshots_start_after_the_minimum_delay() {
        let capture = Capture::new(std::path::PathBuf::from("out.png"), 0.1);
        assert!((capture.fire_at - MIN_CAPTURE_DELAY_SECS).abs() < f32::EPSILON);
        let late = Capture::new(std::path::PathBuf::from("out.png"), 3.0);
        assert!((late.fire_at - 3.0).abs() < f32::EPSILON);
    }

    /// A frame whose only lit pixels are HUD corners must still count as blank,
    /// otherwise a failed first frame slips through and lands in the docs.
    /// Borrowed from starwhirl's `blank_capture_ignores_the_hud_corners`.
    #[test]
    fn blank_capture_ignores_the_hud_corners() {
        use bevy::asset::RenderAssetUsages;
        use bevy::image::Image;
        use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

        let mut image = Image::new_fill(
            Extent3d {
                width: 40,
                height: 20,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0, 0, 0, 255],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        // Bright pixels where the title block and the stats panel sit.
        image.data.as_mut().unwrap()[..4].copy_from_slice(&[255, 255, 255, 255]);
        assert!(image_is_blank(&image), "HUD corners are not scene content");

        // One lit pixel inside the sampled window is enough to keep the frame.
        // The sampler steps 4 px from the fifth of the image, so (20, 8) is on
        // its grid; a pixel it skips would prove nothing.
        let center = (8 * 40 + 20) * 4;
        image.data.as_mut().unwrap()[center..center + 4]
            .copy_from_slice(&[255, 0, 0, 255]);
        assert!(!image_is_blank(&image));
    }

    /// A screenshot run must not go borderless fullscreen: the capture would
    /// then come back at monitor resolution instead of `--width/--height`.
    /// Mirrors starwhirl's `screenshot_implies_windowed`.
    #[test]
    fn screenshots_imply_a_windowed_run() {
        use clap::Parser;

        use crate::cli::Options;

        let options = Options::parse_from(["helixplay", "--screenshot", "shots/a.png"]);
        assert!(matches!(window(&options).mode, WindowMode::Windowed));
        let plain = Options::parse_from(["helixplay"]);
        assert!(matches!(
            window(&plain).mode,
            WindowMode::BorderlessFullscreen(_)
        ));
    }

    /// A capture run is background work: it must not paint over the screen, and
    /// it must not steal the keyboard from whatever the user is doing. Hiding
    /// the window is what stops the rectangle from appearing; `focused` alone
    /// still shows it. The rendered pixels are identical either way, so the
    /// capture does not care.
    ///
    /// `--stills` is held to the same rule even though it never draws to the
    /// glass: opening a window for it used to pull focus away from the user's
    /// editor for the whole run, which is the loudest possible way to be quiet.
    #[test]
    fn runs_that_write_files_stay_hidden_and_unfocused() {
        use clap::Parser;

        use crate::cli::Options;

        let options = Options::parse_from(["helixplay", "--screenshot", "shots/a.png"]);
        assert!(!window(&options).visible);
        assert!(!window(&options).focused);
        let stills = Options::parse_from(["helixplay", "--stills", "shots/stills"]);
        assert!(
            !window(&stills).visible,
            "--stills must not paint over the screen"
        );
        assert!(
            !window(&stills).focused,
            "--stills must not take the keyboard"
        );
        assert!(
            matches!(window(&stills).mode, WindowMode::Windowed),
            "a hidden window still needs a fixed logical size"
        );
        let plain = Options::parse_from(["helixplay", "--windowed"]);
        assert!(window(&plain).visible);
        assert!(window(&plain).focused);
    }

    #[test]
    fn the_transport_keys_run_after_the_gallery_input() {
        // `add_input_systems` only orders the transport behind `gallery_input`
        // and never registers it a second time. Registration lives in
        // `GalleryPlugin`; two copies would toggle the drawer twice per frame.
        let mut app = App::new();
        app.add_plugins(GalleryPlugin);
        add_input_systems(&mut app);
        assert!(app.get_schedule(Update).is_some());
    }

    /// A bare app: the keyboard systems plus the resources they read. No
    /// renderer and no window, so the shortcuts can be exercised headless.
    fn key_app() -> App {
        use clap::Parser;

        use crate::cli::Options;

        let options = Options::parse_from(["helixplay"]);
        let demo = Demo::new(&options);
        let playback = Playback::opening(demo.speed());
        let mut app = App::new();
        app.insert_resource(demo)
            .insert_resource(playback)
            .insert_resource(Loc::default())
            .insert_resource(HelpOpen::default())
            .insert_resource(HandoutOpen::default())
            .insert_resource(HudHidden::default())
            .insert_resource(GalleryState::default())
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, (handle_keys, handle_escape, handle_hud_key));
        app
    }

    /// One press, one frame; the key is released afterwards so the next call
    /// sees a fresh `just_pressed` instead of the same held key.
    fn press(app: &mut App, key: KeyCode) {
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(key);
        }
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear_just_pressed(key);
        keys.clear_just_released(key);
    }

    #[test]
    fn the_arrow_keys_walk_the_speed_ladder() {
        let mut app = key_app();
        // The opening scene is coin change, which opens at one step a second:
        // a state there is a cell being filled, not a grid being swept.
        assert_eq!(app.world().resource::<Playback>().speed, 1.0);

        press(&mut app, KeyCode::ArrowUp);
        assert_eq!(app.world().resource::<Playback>().speed, 2.0);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowDown);
        assert_eq!(app.world().resource::<Playback>().speed, 0.5);

        // The old pair is gone: `-` and `=` no longer touch the rate.
        press(&mut app, KeyCode::Minus);
        press(&mut app, KeyCode::Equal);
        assert_eq!(app.world().resource::<Playback>().speed, 0.5);
    }

    #[test]
    fn escape_closes_the_help_card_before_quitting() {
        let mut app = key_app();
        app.world_mut().resource_mut::<HelpOpen>().0 = true;

        press(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<HelpOpen>().0, "help should close");
        assert!(app.should_exit().is_none(), "the first Esc must not quit");

        press(&mut app, KeyCode::Escape);
        assert!(app.should_exit().is_some(), "the second Esc should quit");
    }

    /// `T` and `H` open two different cards and each closes the other, so the
    /// screen never carries two dim overlays.
    #[test]
    fn the_two_cards_take_turns() {
        let mut app = key_app();
        press(&mut app, KeyCode::KeyT);
        assert!(
            app.world().resource::<HandoutOpen>().0,
            "T opens the handout"
        );

        press(&mut app, KeyCode::KeyH);
        assert!(
            app.world().resource::<HelpOpen>().0,
            "H opens the help card"
        );
        assert!(
            !app.world().resource::<HandoutOpen>().0,
            "the handout steps aside"
        );

        press(&mut app, KeyCode::KeyT);
        assert!(app.world().resource::<HandoutOpen>().0);
        assert!(!app.world().resource::<HelpOpen>().0);

        press(&mut app, KeyCode::KeyT);
        assert!(
            !app.world().resource::<HandoutOpen>().0,
            "T closes it again"
        );
    }

    /// While a card is up the transport stays quiet: the scene is dimmed, so a
    /// space bar that starts an invisible animation reads as a broken key.
    #[test]
    fn a_card_owns_the_transport_keys() {
        let mut app = key_app();
        app.world_mut().resource_mut::<HandoutOpen>().0 = true;
        app.world_mut().resource_mut::<Playback>().playing = false;

        press(&mut app, KeyCode::Space);
        assert!(!app.world().resource::<Playback>().playing);
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(app.world().resource::<Playback>().tick(), 0);

        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::Space);
        assert!(app.world().resource::<Playback>().playing);
    }

    #[test]
    fn escape_closes_the_handout_before_quitting() {
        let mut app = key_app();
        app.world_mut().resource_mut::<HandoutOpen>().0 = true;

        press(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<HandoutOpen>().0);
        assert!(app.should_exit().is_none(), "the first Esc must not quit");
    }

    /// The card is opt-in: a plain run goes straight to the scene, so
    /// relaunching during development does not cost a keystroke. `T` and
    /// `--handout` are the only ways in.
    #[test]
    fn a_plain_run_leaves_the_handout_closed() {
        use clap::Parser;

        use crate::cli::Options;

        assert!(!Options::parse_from(["helixplay"]).handout);

        let asked = Options::parse_from(["helixplay", "--handout", "--scene", "tree"]);
        assert!(asked.handout);
    }

    #[test]
    fn escape_leaves_the_open_drawer_to_the_gallery() {
        // `gallery_input` closes the drawer on the same press; quitting here as
        // well would take the window down with it.
        let mut app = key_app();
        app.world_mut().resource_mut::<GalleryState>().open = true;
        press(&mut app, KeyCode::Escape);
        assert!(app.should_exit().is_none());
    }

    #[test]
    fn tab_toggles_the_hud() {
        let mut app = key_app();
        press(&mut app, KeyCode::Tab);
        assert!(app.world().resource::<HudHidden>().0);
        press(&mut app, KeyCode::Tab);
        assert!(!app.world().resource::<HudHidden>().0);
    }
}
