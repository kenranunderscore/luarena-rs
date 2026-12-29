use std::{
    path::Path,
    sync::{
        atomic::AtomicBool,
        mpsc::{self, TryRecvError},
        Arc,
    },
    time::Duration,
};

use clap::Parser;
use game::*;
use render::GameRenderer;
use settings::*;

use crate::render::load_sprite;

mod character;
mod color;
mod config;
mod game;
mod math_utils;
mod render;
mod settings;
mod stats;

fn main() -> Result<(), String> {
    let cli = config::Cli::parse();
    match cli.mode {
        config::Mode::Battle {
            battle_configuration,
            headless,
        } => {
            if headless {
                // FIXME: get rid of unwraps
                let mut game = Game::with_characters(
                    &battle_configuration.characters,
                    battle_configuration.quiet,
                )
                .unwrap();
                let _ = run_game_headless(&mut game, battle_configuration).unwrap();
            } else {
                with_gui(|writer, cancel| {
                    let character_dirs = battle_configuration.characters.clone();
                    let cancel = cancel.clone();
                    let battle_configuration = battle_configuration.clone();
                    std::thread::spawn(move || {
                        let mut game =
                            Game::with_characters(&character_dirs, battle_configuration.quiet)?;
                        let delay = Duration::from_millis(7);
                        run_game(&mut game, battle_configuration, &delay, writer, cancel)
                    })
                })?;
            }
        }
        config::Mode::Replay { recording } => with_gui(|writer, cancel| {
            let recording = recording.clone();
            let cancel = cancel.clone();
            std::thread::spawn(move || {
                let delay = Duration::from_millis(5);
                run_replay(&recording, writer, &delay, cancel)
            })
        })?,
    };
    Ok(())
}

fn run_replay(
    history_file: &Path,
    sender: mpsc::Sender<StepEvents>,
    delay: &Duration,
    cancel: Arc<AtomicBool>,
) -> Result<(), String> {
    let _f = std::fs::File::open(history_file)
        .map_err(|e| format!("Could not load {history_file:?}. Error: {e}"))?;
    let steps: Vec<StepEvents> = vec![];
    for step_events in steps {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            break;
        }
        sender
            .send(step_events)
            .expect("Failed sending step events");
        std::thread::sleep(*delay);
    }
    Ok(())
}

fn with_gui<F, Err>(run: F) -> Result<(), String>
where
    F: Fn(mpsc::Sender<StepEvents>, &Arc<AtomicBool>) -> std::thread::JoinHandle<Result<(), Err>>,
    Err: std::fmt::Debug,
{
    let (game_writer, game_reader) = mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let game_thread = run(game_writer, &cancel);

    let (mut rl, rl_thread) = raylib::init()
        .log_level(raylib::ffi::TraceLogLevel::LOG_WARNING)
        .size(WIDTH, HEIGHT)
        .title("hello world")
        .msaa_4x()
        .build();
    rl.set_target_fps(120);
    let archer_sheet = load_sprite(&mut rl, &rl_thread, "assets/sprites/archer_sheet.png")?;
    let arrow_sheet = load_sprite(&mut rl, &rl_thread, "assets/sprites/arrow_sheet.png")?;
    let mut renderer = GameRenderer::new(archer_sheet, arrow_sheet);
    let mut done = false;
    while !rl.window_should_close() && !done {
        match game_reader.try_recv() {
            Ok(step_events) => step_events
                .events
                .into_iter()
                .for_each(|e| renderer.process_event(e)),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                done = true;
            }
        }
        let mut d = rl.begin_drawing(&rl_thread);
        renderer.draw(&mut d);
    }

    if game_thread.is_finished() {
        match game_thread.join().unwrap() {
            Ok(_) => println!("Game finished"),
            Err(err) => println!("Crash: {err:?}"),
        }
    } else {
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = game_thread.join();
    }
    Ok(())
}
