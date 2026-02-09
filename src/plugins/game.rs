//! # 游戏核心插件
//! 
//! 游戏状态管理、核心系统

use bevy::prelude::*;
use crate::resources::*;
use crate::systems::health::HealthSystemPlugin;
use crate::GameState;

/// 游戏核心插件
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            // 资源
            .init_resource::<GameSettings>()
            .init_resource::<GameStats>()
            .init_resource::<GameTime>()
            
            // 子插件
            .add_plugins(HealthSystemPlugin)
            
            // 系统
            .add_systems(Update, (
                update_game_time,
                handle_pause_input,
            ))
            .add_systems(OnEnter(GameState::MainMenu), setup_main_menu)
            .add_systems(OnEnter(GameState::Playing), start_game)
            .add_systems(OnEnter(GameState::GameOver), show_game_over);
    }
}

/// 更新游戏时间
fn update_game_time(
    mut game_time: ResMut<GameTime>,
    time: Res<Time>,
    state: Res<State<GameState>>,
) {
    // 只在游戏进行中更新
    if *state.get() == GameState::Playing {
        game_time.update(time.delta_secs());
    }
}

/// 处理暂停输入
fn handle_pause_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    current_state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        match current_state.get() {
            GameState::Playing => next_state.set(GameState::Paused),
            GameState::Paused => next_state.set(GameState::Playing),
            _ => {}
        }
    }
}

/// 设置主菜单
fn setup_main_menu(
    mut commands: Commands,
) {
    info!("Setting up main menu...");
    
    // 创建简单的UI
    commands.spawn((
        Text::new("PUBG Lite\n\nPress SPACE to start"),
        TextFont {
            font_size: 48.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(40.0),
            ..default()
        },
        MainMenuUI,
    ));
}

#[derive(Component)]
struct MainMenuUI;

/// 开始游戏
fn start_game(
    mut commands: Commands,
    menu_query: Query<Entity, With<MainMenuUI>>,
) {
    info!("Starting game...");
    
    // 清理菜单UI
    for entity in menu_query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

/// 显示游戏结束画面
fn show_game_over(
    mut commands: Commands,
    stats: Res<GameStats>,
) {
    info!("Game Over!");
    info!("Stats - Kills: {}, Accuracy: {:.1}%", stats.kills, stats.accuracy() * 100.0);
    
    commands.spawn((
        Text::new(format!(
            "GAME OVER\n\nKills: {}\nAccuracy: {:.1}%\nTime: {:.0}s\n\nPress R to restart",
            stats.kills,
            stats.accuracy() * 100.0,
            stats.game_time
        )),
        TextFont {
            font_size: 36.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.3, 0.3)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(30.0),
            ..default()
        },
    ));
}

/// 主菜单输入处理
pub fn main_menu_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    current_state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if *current_state.get() == GameState::MainMenu {
        if keyboard.just_pressed(KeyCode::Space) {
            next_state.set(GameState::Loading);
        }
    }
}
