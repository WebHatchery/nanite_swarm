//! Nanite Swarm - A self-replicating AI simulation.
//!
//! The binary entrypoint owns application construction and the platform loop.
//! Frame orchestration lives in [`update`] so this file stays focused on
//! wiring the game's top-level dependencies together.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::debug::DebugOverlay;
use macroquad_toolkit::settings::GameSettings;

mod assets;
mod audio;
mod capture_scenes;
mod data;
mod directives;
mod engine;
mod game_data_validation;
pub mod release;
mod research_runtime;
mod screens;
mod session;
mod state;
mod ui;
#[path = "main/update.rs"]
mod update;

use assets::GameTextures;
use data::{load_game_config, load_game_data, load_ui_theme, GameDataContext};
use engine::{ResearchState, ResearchTree};
use game_data_validation::validate_game_data;
use session::GameSession;
use state::GAME_NAME;
use std::ops::{Deref, DerefMut};

/// Game phases/screens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GamePhase {
    MainMenu,
    Playing,
    Research,
    SeedShip,
    Interplanetary,
    Records,
    /// A ship is on its way. The world is not being simulated while it plays.
    Launch,
    /// The system is spent. Reachable once and then only by choice.
    CampaignComplete,
}

/// Application coordinator and durable session state.
pub struct Game {
    phase: GamePhase,
    session: GameSession,
    research_tree: ResearchTree,
    research_state: ResearchState,
    settings: GameSettings,
    audio_mix: state::AudioMix,
    audio: audio::GameAudio,
    debug_overlay: DebugOverlay,
    /// Staging a still frame for the screenshot harness.
    capture_still: bool,
    textures: GameTextures,
    config: data::GameConfig,
    ui_theme: data::UiTheme,
    research_viewport: screens::ResearchViewport,
    research_return_phase: GamePhase,
    launch_confirmation_target: Option<usize>,
}

fn slot_name(index: usize) -> &'static str {
    GameSession::slot_name(index)
}

fn save_path(index: usize) -> String {
    GameSession::save_path(index)
}

impl Deref for Game {
    type Target = GameSession;

    fn deref(&self) -> &Self::Target {
        &self.session
    }
}

impl DerefMut for Game {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.session
    }
}

impl Game {
    pub async fn new() -> Self {
        // Rajdhani's dynamic glyph atlas can resize several times on the first
        // text-heavy gameplay frame. WebGL then tries to flush batches that
        // still refer to the deleted atlas textures. Macroquad's built-in font
        // has a stable, prebuilt atlas and avoids that first-frame corruption.
        macroquad_toolkit::ui::use_macroquad_default_ui_font();
        #[cfg(not(target_arch = "wasm32"))]
        let config = load_game_config();
        #[cfg(target_arch = "wasm32")]
        let config = load_game_config().await;

        #[cfg(not(target_arch = "wasm32"))]
        let ui_theme = load_ui_theme();
        #[cfg(target_arch = "wasm32")]
        let ui_theme = load_ui_theme().await;

        #[cfg(not(target_arch = "wasm32"))]
        let game_data = load_game_data();
        #[cfg(target_arch = "wasm32")]
        let game_data = load_game_data().await;

        validate_game_data(&game_data)
            .unwrap_or_else(|error| panic!("game data validation failed: {error}"));

        let data = GameDataContext::new(game_data);
        let settings = macroquad_toolkit::menu::install(
            GAME_NAME,
            macroquad_toolkit::settings::SettingsFeatures {
                audio: true,
                fullscreen: true,
                text_scale: true,
                show_fps: true,
                effects: true,
                default_speed: true,
                ..Default::default()
            },
        );
        if capture::capture_requested("NANITE_SWARM") {
            set_fullscreen(false);
        }
        macroquad_toolkit::menu::set_pause_actions(&[macroquad_toolkit::menu::PauseAction {
            id: "save",
            label: "Save Campaign",
        }]);

        let session = GameSession::new(config.clone(), data, 42);
        let textures = GameTextures::load(session.data.data()).await;
        let research_tree = ResearchTree::from_data(session.data.data());
        let research_state = ResearchState::from_data(session.data.data());
        let audio = audio::GameAudio::load().await;

        let mut game = Self {
            phase: GamePhase::MainMenu,
            session,
            research_tree,
            research_state,
            settings,
            audio_mix: state::AudioMix::default(),
            audio,
            debug_overlay: DebugOverlay::new(),
            capture_still: false,
            textures,
            config,
            ui_theme,
            research_viewport: screens::ResearchViewport::default(),
            research_return_phase: GamePhase::Playing,
            launch_confirmation_target: None,
        };
        let preferred_speed = game.settings.default_speed;
        game.session.campaign.apply_preferred_speed(preferred_speed);
        game
    }
}

fn window_conf() -> Conf {
    capture::capture_window_conf("NANITE_SWARM", "Nanite Swarm", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    // Screenshot harness: when NANITE_SWARM_CAPTURE_PATH is set, seed a scene,
    // simulate deterministic frames, write a PNG, and exit.
    if let Some(configs) = capture::CaptureConfig::all_from_env("NANITE_SWARM") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |_dt| frame(&mut game)).await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        frame(&mut game);
        analytics.update(
            !macroquad_toolkit::menu::is_open()
                && matches!(
                    game.phase,
                    GamePhase::Playing
                        | GamePhase::Research
                        | GamePhase::SeedShip
                        | GamePhase::Interplanetary
                )
                && !game.session.campaign.current().paused,
        );
        next_frame().await;
    }
}

/// One frame of the game under the shared menu.
fn frame(game: &mut Game) {
    macroquad_toolkit::menu::set_in_game(!matches!(
        game.phase,
        GamePhase::MainMenu | GamePhase::CampaignComplete
    ));
    if macroquad_toolkit::menu::begin_frame() {
        game.update();
        macroquad_toolkit::ui::end_frame_neighbours();
        macroquad_toolkit::menu::end_frame();
    }
    while let Some(event) = macroquad_toolkit::menu::take_event() {
        game.handle_menu(event);
    }
}
