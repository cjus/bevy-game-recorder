use bevy::{
    app::TerminalCtrlCHandlerPlugin, audio::PlaybackSettings, prelude::*, window::ExitCondition,
};
use bevy_game_recorder::{Recorder, RecorderPlugin, RecordingConfig};
const TITLE: &str = "Bevy Game Recorder Demo";
#[derive(Component)]
struct Moving;
#[derive(Component)]
struct Status;
fn main() {
    let mut args = std::env::args().skip(1);
    let mut takes = Takes::default();
    let mut recording = None;
    let mut start_after = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--record" if recording.is_none() => {
                let output = args.next().expect("--record requires an output.mp4 path");
                recording = Some(RecordingConfig::new(&output, TITLE));
                takes = Takes {
                    first: Some(output.into()),
                    made: 1,
                };
            }
            "--start-after" if start_after.is_none() => {
                let seconds = args.next().and_then(|s| s.parse::<f32>().ok());
                start_after = Some(StartAfter(
                    seconds.expect("--start-after requires a number of seconds"),
                ))
            }
            "--help" => {
                println!(
                    "demo [--record output.mp4] [--start-after seconds]\n--start-after holds the recording back for that long, as a game would while it loads.\nSpace: stop and save. R: record again, to output-2.mp4 and so on. Escape, window close, ⌘Q or Ctrl+C: save and quit.\nA quiet test tone plays to verify application audio."
                );
                return;
            }
            _ => panic!("Unknown or repeated argument: {arg}; use --help"),
        }
    }
    // Use bundle resources when launched via Finder/open, without relying on cwd.
    let bundled_assets = std::env::current_exe().ok().and_then(|exe| {
        let assets = exe.parent()?.join("../Resources/assets");
        assets
            .is_dir()
            .then(|| assets.to_string_lossy().into_owned())
    });
    let assets = AssetPlugin {
        file_path: bundled_assets.unwrap_or_else(|| "assets".into()),
        ..default()
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(assets)
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: TITLE.into(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    close_when_requested: false,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                // The recorder handles Ctrl+C, so it can finalize the MP4 first.
                .disable::<TerminalCtrlCHandlerPlugin>(),
        )
        .add_plugins(RecorderPlugin(recording))
        .insert_resource(start_after.unwrap_or(StartAfter(0.)))
        .insert_resource(takes)
        .add_systems(Startup, (setup, hold))
        .add_systems(Update, (animate, start, record_again))
        .run();
}
/// How long `--start-after` holds the recording back, in seconds; zero without the flag.
#[derive(Resource)]
struct StartAfter(f32);
/// Holding in `Startup` is early enough: the recorder starts by itself on the third update.
fn hold(after: Res<StartAfter>, mut recorder: ResMut<Recorder>) {
    if after.0 > 0. {
        recorder.hold();
    }
}
fn start(time: Res<Time>, after: Res<StartAfter>, mut recorder: ResMut<Recorder>) {
    if after.0 > 0. && time.elapsed_secs() >= after.0 {
        recorder.start();
    }
}
/// The recordings made in this run: `--record`'s file, and how many there have been.
#[derive(Resource, Default)]
struct Takes {
    first: Option<std::path::PathBuf>,
    made: u32,
}
/// R records again once the last recording is over, to `gameplay-2.mp4` after `gameplay.mp4`.
fn record_again(
    keys: Res<ButtonInput<KeyCode>>,
    mut takes: ResMut<Takes>,
    mut recorder: ResMut<Recorder>,
) {
    let Some(first) = takes
        .first
        .clone()
        .filter(|_| keys.just_pressed(KeyCode::KeyR))
    else {
        return;
    };
    let take = takes.made + 1;
    let name = first.file_stem().unwrap_or_default().to_string_lossy();
    let output = first.with_file_name(format!("{name}-{take}.mp4"));
    if recorder.record(RecordingConfig::new(output, TITLE)) {
        takes.made = take;
    }
}
fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_color(Color::srgb(0.1, 0.7, 0.9), Vec2::new(140., 140.)),
        Moving,
    ));
    commands.spawn((
        Text::new("Recorder demo"),
        TextFont {
            font_size: FontSize::Px(26.),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            left: px(20),
            ..default()
        },
        Status,
    ));
    commands.spawn((
        AudioPlayer::new(assets.load("tone.wav")),
        PlaybackSettings::LOOP,
    ));
}
fn animate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut recorder: ResMut<Recorder>,
    mut sprites: Query<&mut Transform, With<Moving>>,
    mut text: Query<&mut Text, With<Status>>,
) {
    if keys.just_pressed(KeyCode::Space) {
        recorder.stop();
    }
    if keys.just_pressed(KeyCode::Escape) {
        recorder.quit();
    }
    for mut transform in &mut sprites {
        transform.translation.x = time.elapsed_secs().sin() * 350.;
        transform.rotation = Quat::from_rotation_z(time.elapsed_secs());
    }
    for mut text in &mut text {
        **text = format!(
            "BEVY GAME RECORDER | {:.1}s\n{}\nSpace: save   R: record again   Esc: save and quit",
            time.elapsed_secs(),
            recorder
                .state
                .as_ref()
                .map_or("Recording OFF".into(), |s| format!("{s:?}"))
        );
    }
}
