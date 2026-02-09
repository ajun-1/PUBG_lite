//! # PUBG Lite - 打怪模式
//! 
//! 完整的单机打怪射击游戏

use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::window::CursorGrabMode;
use bevy_rapier3d::prelude::*;
use std::f32::consts::PI;

// ============================================================================
// 游戏常量
// ============================================================================

const PLAYER_SPEED: f32 = 5.0;
const PLAYER_SPRINT_SPEED: f32 = 8.0;
const PLAYER_JUMP_FORCE: f32 = 6.0;
const BULLET_SPEED: f32 = 100.0;
const BULLET_DAMAGE: f32 = 25.0;
const MONSTER_SPEED: f32 = 3.0;
const MONSTER_ATTACK_RANGE: f32 = 2.0;
const MONSTER_ATTACK_DAMAGE: f32 = 10.0;
const PICKUP_RANGE: f32 = 3.0;

// 地图常量
const MAP_SIZE: f32 = 2000.0;           // 地图尺寸 2000x2000
const MAP_HALF: f32 = MAP_SIZE / 2.0;   // 半径 1000
const ZONE_SHRINK_DELAY: f32 = 60.0;    // 每次缩圈前等待时间(秒)
const ZONE_SHRINK_TIME: f32 = 30.0;     // 缩圈过程时间(秒)
const ZONE_DAMAGE_BASE: f32 = 1.0;      // 基础毒圈伤害
const ZONE_PHASES: usize = 6;           // 总缩圈次数

// ============================================================================
// 游戏状态
// ============================================================================

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    Playing,
    Paused,
    GameOver,
}

// ============================================================================
// UI 标记组件
// ============================================================================

#[derive(Component)]
pub struct MainMenuUI;

#[derive(Component)]
pub struct GameOverUI;

#[derive(Component)]
pub struct StartButton;

#[derive(Component)]
pub struct RestartButton;

#[derive(Component)]
pub struct GameOverStats;

#[derive(Component)]
pub struct AnimatedText {
    pub timer: f32,
    pub target_scale: f32,
}

/// 游戏实体标记（用于清理）
#[derive(Component)]
pub struct GameEntity;

// ============================================================================
// 组件定义
// ============================================================================

/// 玩家组件
#[derive(Component)]
pub struct Player {
    pub health: f32,
    pub max_health: f32,
    pub speed: f32,
    pub is_grounded: bool,
    pub current_weapon: WeaponType,
    pub ammo: u32,
    pub max_ammo: u32,
    pub kills: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            health: 100.0,
            max_health: 100.0,
            speed: PLAYER_SPEED,
            is_grounded: true,
            current_weapon: WeaponType::Rifle,
            ammo: 30,
            max_ammo: 30,
            kills: 0,
        }
    }
}

/// 相机控制器
#[derive(Component)]
pub struct CameraController {
    pub sensitivity: f32,
    pub pitch: f32,
    pub yaw: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            sensitivity: 0.003,
            pitch: 0.0,
            yaw: 0.0,
        }
    }
}

/// 第一人称相机
#[derive(Component)]
pub struct FirstPersonCamera;

/// 武器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponType {
    Pistol,
    Rifle,
    Shotgun,
}

/// 武器组件
#[derive(Component)]
pub struct Weapon {
    pub weapon_type: WeaponType,
    pub fire_rate: f32,     // 射击间隔
    pub last_shot: f32,     // 上次射击时间
    pub damage: f32,
    pub ammo_per_shot: u32,
}

impl Weapon {
    pub fn rifle() -> Self {
        Self {
            weapon_type: WeaponType::Rifle,
            fire_rate: 0.1,
            last_shot: 0.0,
            damage: 25.0,
            ammo_per_shot: 1,
        }
    }
}

/// 子弹组件
#[derive(Component)]
pub struct Bullet {
    pub damage: f32,
    pub lifetime: f32,
}

/// 怪物组件
#[derive(Component, Clone, Copy)]
pub struct Monster {
    pub health: f32,
    pub max_health: f32,
    pub speed: f32,
    pub attack_damage: f32,
    pub attack_cooldown: f32,
    pub last_attack: f32,
    pub monster_type: MonsterType,
}

#[derive(Debug, Clone, Copy)]
pub enum MonsterType {
    Zombie,     // 普通僵尸
    Runner,     // 快速僵尸
    Tank,       // 坦克僵尸
}

impl Monster {
    pub fn zombie() -> Self {
        Self {
            health: 50.0,
            max_health: 50.0,
            speed: MONSTER_SPEED,
            attack_damage: MONSTER_ATTACK_DAMAGE,
            attack_cooldown: 1.0,
            last_attack: 0.0,
            monster_type: MonsterType::Zombie,
        }
    }
    
    pub fn runner() -> Self {
        Self {
            health: 30.0,
            max_health: 30.0,
            speed: MONSTER_SPEED * 1.8,
            attack_damage: MONSTER_ATTACK_DAMAGE * 0.7,
            attack_cooldown: 0.5,
            last_attack: 0.0,
            monster_type: MonsterType::Runner,
        }
    }
    
    pub fn tank() -> Self {
        Self {
            health: 200.0,
            max_health: 200.0,
            speed: MONSTER_SPEED * 0.5,
            attack_damage: MONSTER_ATTACK_DAMAGE * 2.5,
            attack_cooldown: 2.0,
            last_attack: 0.0,
            monster_type: MonsterType::Tank,
        }
    }
}

/// 可拾取物品组件
#[derive(Component)]
pub struct Pickup {
    pub pickup_type: PickupType,
}

#[derive(Debug, Clone, Copy)]
pub enum PickupType {
    HealthPack,     // 医疗包 +50血
    AmmoCrate,      // 弹药箱 +30发
    SpeedBoost,     // 速度提升
}

/// 玩家背包
#[derive(Component, Default)]
pub struct Inventory {
    pub items: Vec<InventoryItem>,
    pub max_slots: usize,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            max_slots: 20,
        }
    }
    
    pub fn add_item(&mut self, item: InventoryItem) -> bool {
        if self.items.len() < self.max_slots {
            // 尝试堆叠
            for existing in &mut self.items {
                if existing.item_type == item.item_type && existing.quantity < existing.max_stack {
                    let add = (item.quantity).min(existing.max_stack - existing.quantity);
                    existing.quantity += add;
                    return true;
                }
            }
            self.items.push(item);
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone)]
pub struct InventoryItem {
    pub item_type: ItemType,
    pub quantity: u32,
    pub max_stack: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemType {
    Bandage,
    Medkit,
    Ammo556,
    Ammo762,
    Grenade,
}

/// UI 相关组件
#[derive(Component)]
pub struct HealthBar;

#[derive(Component)]
pub struct AmmoDisplay;

#[derive(Component)]
pub struct KillCounter;

#[derive(Component)]
pub struct Crosshair;

#[derive(Component)]
pub struct InventoryUI;

/// 拾取提示UI
#[derive(Component)]
pub struct PickupPrompt;

/// 枪口火焰特效
#[derive(Component)]
pub struct MuzzleFlash {
    pub lifetime: f32,
}

/// 击中特效
#[derive(Component)]
pub struct HitEffect {
    pub lifetime: f32,
}

/// 受伤屏幕特效
#[derive(Component)]
pub struct DamageFlash;

/// 游戏资源
#[derive(Resource)]
pub struct GameAssets {
    pub monster_mesh: Handle<Mesh>,
    pub monster_material: Handle<StandardMaterial>,
    pub bullet_mesh: Handle<Mesh>,
    pub bullet_material: Handle<StandardMaterial>,
    pub muzzle_flash_mesh: Handle<Mesh>,
    pub muzzle_flash_material: Handle<StandardMaterial>,
    pub hit_effect_mesh: Handle<Mesh>,
    pub hit_effect_material: Handle<StandardMaterial>,
    pub font: Handle<Font>,
}

#[derive(Resource)]
pub struct WaveSystem {
    pub current_wave: u32,
    pub monsters_remaining: u32,
    pub monsters_to_spawn: u32,
    pub spawn_timer: Timer,
    pub wave_cooldown: Timer,
    pub is_wave_active: bool,
}

impl Default for WaveSystem {
    fn default() -> Self {
        Self {
            current_wave: 0,
            monsters_remaining: 0,
            monsters_to_spawn: 0,
            spawn_timer: Timer::from_seconds(2.0, TimerMode::Repeating),
            wave_cooldown: Timer::from_seconds(5.0, TimerMode::Once),
            is_wave_active: false,
        }
    }
}

#[derive(Resource, Default)]
pub struct InventoryOpen(pub bool);

/// 受伤闪屏状态
#[derive(Resource)]
pub struct DamageFlashState {
    pub intensity: f32,
}

impl Default for DamageFlashState {
    fn default() -> Self {
        Self { intensity: 0.0 }
    }
}

/// 昼夜循环系统
#[derive(Resource)]
pub struct DayNightCycle {
    pub time_of_day: f32,      // 0.0 - 1.0 (0=午夜, 0.25=日出, 0.5=正午, 0.75=日落)
    pub cycle_speed: f32,      // 一天循环的速度
    pub is_day: bool,
}

impl Default for DayNightCycle {
    fn default() -> Self {
        Self {
            time_of_day: 0.35,   // 从早上开始
            cycle_speed: 0.02,   // 约50秒一个完整昼夜
            is_day: true,
        }
    }
}

/// 缩圈/毒圈系统
#[derive(Resource)]
pub struct ZoneSystem {
    pub current_phase: usize,           // 当前阶段 (0-6)
    pub current_center: Vec2,           // 当前圈中心
    pub current_radius: f32,            // 当前安全区半径
    pub target_center: Vec2,            // 目标圈中心
    pub target_radius: f32,             // 目标安全区半径
    pub shrink_timer: Timer,            // 缩圈倒计时
    pub is_shrinking: bool,             // 是否正在缩圈
    pub shrink_progress: f32,           // 缩圈进度 0-1
    pub damage_per_second: f32,         // 每秒伤害
    pub phase_started: bool,            // 是否已开始当前阶段
}

impl Default for ZoneSystem {
    fn default() -> Self {
        Self {
            current_phase: 0,
            current_center: Vec2::ZERO,
            current_radius: MAP_HALF,
            target_center: Vec2::ZERO,
            target_radius: MAP_HALF,
            shrink_timer: Timer::from_seconds(ZONE_SHRINK_DELAY, TimerMode::Once),
            is_shrinking: false,
            shrink_progress: 0.0,
            damage_per_second: ZONE_DAMAGE_BASE,
            phase_started: false,
        }
    }
}

/// 毒圈视觉效果标记
#[derive(Component)]
pub struct ZoneVisual;

/// 小地图UI标记
#[derive(Component)]
pub struct MinimapUI;

/// 小地图圈标记
#[derive(Component)]
pub struct MinimapZone;

/// 小地图玩家标记
#[derive(Component)]
pub struct MinimapPlayer;

/// 太阳光标记
#[derive(Component)]
pub struct SunLight;

/// 天空球标记
#[derive(Component)]
pub struct SkySphere;

/// 游戏结算统计
#[derive(Resource, Default)]
pub struct GameStats {
    pub total_kills: u32,
    pub waves_survived: u32,
    pub damage_dealt: f32,
    pub damage_taken: f32,
}

// ============================================================================
// 插件
// ============================================================================

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app
            .init_state::<GameState>()
            .init_resource::<WaveSystem>()
            .init_resource::<InventoryOpen>()
            .init_resource::<DamageFlashState>()
            .init_resource::<GameStats>()
            .init_resource::<ZoneSystem>()
            // 主菜单
            .add_systems(OnEnter(GameState::MainMenu), setup_main_menu)
            .add_systems(Update, main_menu_system.run_if(in_state(GameState::MainMenu)))
            .add_systems(OnExit(GameState::MainMenu), cleanup_main_menu)
            // 游戏中
            .add_systems(OnEnter(GameState::Playing), (setup_game, setup_ui, start_game))
            .add_systems(Update, (
                player_movement,
                camera_look,
                player_shoot,
                bullet_system,
                effects_system,
                monster_ai,
                monster_attack,
                pickup_system,
                update_pickup_prompt,
                wave_system,
                check_player_death,
                damage_flash_system,
                day_night_cycle_system,
                zone_system,
                zone_damage_system,
                update_minimap,
            ).run_if(in_state(GameState::Playing)))
            .add_systems(Update, (
                update_hud,
                update_wave_ui,
                toggle_inventory,
            ).run_if(in_state(GameState::Playing)))
            .add_systems(OnExit(GameState::Playing), cleanup_game)
            // 游戏结束
            .add_systems(OnEnter(GameState::GameOver), setup_game_over)
            .add_systems(Update, game_over_system.run_if(in_state(GameState::GameOver)))
            .add_systems(OnExit(GameState::GameOver), cleanup_game_over)
            // 全局
            .add_systems(Update, handle_global_input);
    }
}

// ============================================================================
// 启动系统
// ============================================================================

fn setup_game(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut windows: Query<&mut Window>,
    asset_server: Res<AssetServer>,
) {
    // 加载中文字体
    let font: Handle<Font> = asset_server.load("fonts/msyh.ttc");
    
    // 先不锁定鼠标，等玩家点击后再锁定
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::Confined;
        window.cursor_options.visible = false;
    }
    
    // 存储游戏资源
    let monster_mesh = meshes.add(Capsule3d::new(0.5, 1.5));
    let monster_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.2, 0.2),
        ..default()
    });
    let bullet_mesh = meshes.add(Sphere::new(0.05));
    let bullet_material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.9, 0.3),
        emissive: LinearRgba::new(5.0, 4.5, 0.0, 1.0),
        ..default()
    });
    
    // 枪口火焰特效
    let muzzle_flash_mesh = meshes.add(Sphere::new(0.15));
    let muzzle_flash_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.6, 0.1, 0.9),
        emissive: LinearRgba::new(10.0, 5.0, 1.0, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    
    // 击中特效
    let hit_effect_mesh = meshes.add(Sphere::new(0.3));
    let hit_effect_material = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.3, 0.1, 0.8),
        emissive: LinearRgba::new(8.0, 2.0, 0.5, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    
    commands.insert_resource(GameAssets {
        monster_mesh,
        monster_material,
        bullet_mesh,
        bullet_material,
        muzzle_flash_mesh,
        muzzle_flash_material,
        hit_effect_mesh,
        hit_effect_material,
        font,
    });
    
    // ==================== 逼真的光照设置 ====================
    // 环境光 - 初始为明亮的白天
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.9, 0.9, 1.0),
        brightness: 800.0,
    });
    
    // 初始化昼夜循环
    commands.insert_resource(DayNightCycle::default());
    
    // 主太阳光 - 带阴影
    commands.spawn((
        DirectionalLight {
            illuminance: 80000.0,  // 更亮的阳光
            shadows_enabled: true,
            color: Color::srgb(1.0, 0.98, 0.9),  // 更白的阳光
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.8, 0.4, 0.0)),
        Name::new("Sun"),
        SunLight,
        GameEntity,
    ));
    
    // ==================== 天空盒（简化版 - 用大球体模拟）====================
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(2500.0))),  // 更大的天空球
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.7, 1.0),  // 更亮的天空
            emissive: LinearRgba::new(0.4, 0.6, 0.9, 1.0),
            unlit: true,
            cull_mode: None,  // 从内部可见
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Name::new("Sky"),
        SkySphere,
        GameEntity,
    ));
    
    // ==================== 大地图地面 (2000x2000) ====================
    // 使用单一大地面避免Z-fighting闪烁问题
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(MAP_SIZE, MAP_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.4, 0.2),
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
        Collider::cuboid(MAP_HALF, 0.1, MAP_HALF),
        RigidBody::Fixed,
        Name::new("Ground"),
        GameEntity,
    ));
    
    // 主干道 - 提高Y值避免Z-fighting
    spawn_road(&mut commands, &mut meshes, &mut materials, Vec3::new(0.0, 0.05, 0.0), true);
    spawn_road(&mut commands, &mut meshes, &mut materials, Vec3::new(0.0, 0.05, 0.0), false);
    
    // 泥土区域 - 提高Y值避免Z-fighting
    let dirt_areas = [
        (25.0, -30.0, 12.0, 8.0),   // 仓库附近
        (-25.0, -20.0, 10.0, 10.0), // 住宅附近
    ];
    for (x, z, w, h) in dirt_areas {
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(w, h))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.45, 0.35, 0.25),
                perceptual_roughness: 0.98,
                ..default()
            })),
            Transform::from_xyz(x, 0.08, z),
            Name::new("Ground_Dirt"),
            GameEntity,
        ));
    }
    
    // 生成障碍物和掩体
    spawn_environment(&mut commands, &mut meshes, &mut materials);
    
    // 生成山丘和陡坡
    spawn_terrain_features(&mut commands, &mut meshes, &mut materials);
    
    // 生成额外的城镇
    spawn_additional_towns(&mut commands, &mut meshes, &mut materials);
    
    // 生成初始拾取物
    spawn_pickups(&mut commands, &mut meshes, &mut materials);
    
    // 生成毒圈视觉效果
    spawn_zone_visual(&mut commands, &mut meshes, &mut materials);
    
    // 玩家
    spawn_player(&mut commands, &mut meshes, &mut materials);
    
    info!("============================================");
    info!("  PUBG Lite - 大逃杀模式");
    info!("============================================");
    info!("  地图大小: 2000x2000");
    info!("  W/A/S/D - 移动");
    info!("  鼠标 - 视角");
    info!("  左键 - 射击");
    info!("  空格 - 跳跃");
    info!("  Shift - 冲刺");
    info!("  E - 拾取物品");
    info!("  Tab - 背包");
    info!("  R - 换弹");
    info!("  ESC - 退出");
    info!("  注意毒圈! 在安全区外会持续受到伤害!");
    info!("============================================");
}

fn spawn_environment(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // ==================== 主建筑物 ====================
    // 大型仓库
    spawn_warehouse(commands, meshes, materials, Vec3::new(25.0, 0.0, -30.0));
    
    // 住宅建筑
    spawn_house(commands, meshes, materials, Vec3::new(-25.0, 0.0, -20.0));
    spawn_house(commands, meshes, materials, Vec3::new(-35.0, 0.0, 15.0));
    
    // 瞭望塔
    spawn_watchtower(commands, meshes, materials, Vec3::new(35.0, 0.0, 20.0));
    
    // 废弃汽车
    spawn_vehicle(commands, meshes, materials, Vec3::new(-10.0, 0.0, -25.0), 0.3);
    spawn_vehicle(commands, meshes, materials, Vec3::new(15.0, 0.0, 25.0), -0.8);
    
    // ==================== 掩体和障碍物 ====================
    // 沙袋掩体
    let sandbag_positions = [
        (8.0, -5.0, 0.0), (-12.0, 8.0, 0.5), (20.0, 5.0, -0.3),
        (-8.0, -20.0, 0.7), (5.0, 15.0, -0.2),
    ];
    for (x, z, rot) in sandbag_positions {
        spawn_sandbag_wall(commands, meshes, materials, Vec3::new(x, 0.0, z), rot);
    }
    
    // 木箱堆
    for i in 0..12 {
        let angle = i as f32 * 0.52;
        let radius = 12.0 + (i as f32 * 1.5);
        let x = angle.cos() * radius;
        let z = angle.sin() * radius - 5.0;
        spawn_crate_stack(commands, meshes, materials, Vec3::new(x, 0.0, z), i % 3);
    }
    
    // ==================== 自然环境 ====================
    // 树木
    let tree_positions = [
        (-40.0, -40.0), (-45.0, -20.0), (-42.0, 10.0), (-38.0, 35.0),
        (40.0, -35.0), (45.0, 0.0), (42.0, 25.0), (38.0, 40.0),
        (-20.0, 45.0), (0.0, 48.0), (20.0, 42.0),
        (-15.0, -45.0), (10.0, -48.0),
        // 额外的树木
        (-48.0, 5.0), (48.0, -15.0), (-25.0, -48.0), (30.0, 48.0),
    ];
    for (i, (x, z)) in tree_positions.iter().enumerate() {
        spawn_tree(commands, meshes, materials, Vec3::new(*x, 0.0, *z), i);
    }
    
    // 岩石
    let rock_positions = [
        (-30.0, -35.0, 2.5), (30.0, -40.0, 1.8), (-35.0, 30.0, 2.2),
        (32.0, 35.0, 3.0), (0.0, -42.0, 1.5), (-5.0, 40.0, 2.0),
        // 更多岩石
        (15.0, -35.0, 1.2), (-20.0, 38.0, 1.5),
    ];
    for (x, z, scale) in rock_positions {
        spawn_rock(commands, meshes, materials, Vec3::new(x, 0.0, z), scale);
    }
    
    // ==================== 路灯 ====================
    let lamp_positions = [
        (0.0, -15.0), (0.0, 15.0), (-15.0, 0.0), (15.0, 0.0),
        (-30.0, 0.0), (30.0, 0.0), (0.0, -30.0), (0.0, 30.0),
    ];
    for (x, z) in lamp_positions {
        spawn_street_lamp(commands, meshes, materials, Vec3::new(x, 0.0, z));
    }
    
    // ==================== 电线杆 ====================
    let power_pole_positions = [
        (-45.0, 0.0), (45.0, 0.0), (0.0, -45.0), (0.0, 45.0),
    ];
    for (x, z) in power_pole_positions {
        spawn_power_pole(commands, meshes, materials, Vec3::new(x, 0.0, z));
    }
    
    // ==================== 弹坑 ====================
    let crater_positions = [
        (12.0, -18.0, 2.0), (-18.0, 12.0, 1.5), (25.0, 8.0, 2.5),
        (-8.0, -28.0, 1.8), (5.0, 35.0, 2.2),
    ];
    for (x, z, size) in crater_positions {
        spawn_crater(commands, meshes, materials, Vec3::new(x, 0.0, z), size);
    }
    
    // ==================== 草丛 ====================
    for i in 0..25 {
        let angle = i as f32 * 0.25;
        let radius = 20.0 + (i as f32 % 5.0) * 8.0;
        let x = angle.cos() * radius;
        let z = angle.sin() * radius;
        spawn_grass_patch(commands, meshes, materials, Vec3::new(x, 0.0, z));
    }
    
    // ==================== 围栏 ====================
    // 北边围栏
    for i in 0..8 {
        let x = -35.0 + i as f32 * 10.0;
        spawn_fence(commands, meshes, materials, Vec3::new(x, 0.0, -50.0), false);
    }
    // 南边围栏
    for i in 0..8 {
        let x = -35.0 + i as f32 * 10.0;
        spawn_fence(commands, meshes, materials, Vec3::new(x, 0.0, 50.0), false);
    }
    // 东西两侧围栏
    for i in 0..8 {
        let z = -35.0 + i as f32 * 10.0;
        spawn_fence(commands, meshes, materials, Vec3::new(-50.0, 0.0, z), true);
        spawn_fence(commands, meshes, materials, Vec3::new(50.0, 0.0, z), true);
    }
}

// 仓库建筑
fn spawn_warehouse(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    let wall_color = Color::srgb(0.55, 0.5, 0.45);
    let roof_color = Color::srgb(0.35, 0.3, 0.28);
    let floor_color = Color::srgb(0.4, 0.38, 0.35);
    let door_color = Color::srgb(0.3, 0.25, 0.2);
    let crate_color = Color::srgb(0.5, 0.4, 0.3);
    let metal_color = Color::srgb(0.4, 0.42, 0.45);
    
    let wall_thickness = 0.3;
    let width = 16.0;
    let depth = 10.0;
    let height = 6.0;
    let door_width = 4.0;
    
    // 地板
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width - wall_thickness, 0.2, depth - wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: floor_color,
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(pos.x, 0.1, pos.z),
        Collider::cuboid((width - wall_thickness) / 2.0, 0.1, (depth - wall_thickness) / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_Floor"),
        GameEntity,
    ));
    
    // 后墙
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width, height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, height / 2.0, pos.z - depth / 2.0),
        Collider::cuboid(width / 2.0, height / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_BackWall"),
        GameEntity,
    ));
    
    // 前墙左侧
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((width - door_width) / 2.0, height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x - (width + door_width) / 4.0, height / 2.0, pos.z + depth / 2.0),
        Collider::cuboid((width - door_width) / 4.0, height / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_FrontWallLeft"),
        GameEntity,
    ));
    
    // 前墙右侧
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((width - door_width) / 2.0, height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x + (width + door_width) / 4.0, height / 2.0, pos.z + depth / 2.0),
        Collider::cuboid((width - door_width) / 4.0, height / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_FrontWallRight"),
        GameEntity,
    ));
    
    // 前墙门上方
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(door_width, height - 4.5, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, height - (height - 4.5) / 2.0, pos.z + depth / 2.0),
        Collider::cuboid(door_width / 2.0, (height - 4.5) / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_FrontWallTop"),
        GameEntity,
    ));
    
    // 左墙
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(wall_thickness, height, depth))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x - width / 2.0, height / 2.0, pos.z),
        Collider::cuboid(wall_thickness / 2.0, height / 2.0, depth / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_LeftWall"),
        GameEntity,
    ));
    
    // 右墙
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(wall_thickness, height, depth))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x + width / 2.0, height / 2.0, pos.z),
        Collider::cuboid(wall_thickness / 2.0, height / 2.0, depth / 2.0),
        RigidBody::Fixed,
        Name::new("Warehouse_RightWall"),
        GameEntity,
    ));
    
    // 屋顶
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width + 1.0, 0.4, depth + 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: roof_color,
            metallic: 0.3,
            ..default()
        })),
        Transform::from_xyz(pos.x, height + 0.2, pos.z),
        Name::new("Warehouse_Roof"),
        GameEntity,
    ));
    
    // 窗户（左右墙）
    for side in [-1.0, 1.0] {
        for offset in [-2.0, 2.0] {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.15, 1.5, 1.5))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgba(0.6, 0.8, 1.0, 0.4),
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })),
                Transform::from_xyz(pos.x + side * (width / 2.0 + 0.1), 4.0, pos.z + offset),
                Name::new("Warehouse_Window"),
                GameEntity,
            ));
        }
    }
    
    // ==================== 内部家具 ====================
    
    // 货架（靠后墙）
    for i in [-5.0, 0.0, 5.0] {
        // 货架框架
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(3.0, 4.0, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: metal_color,
                metallic: 0.8,
                perceptual_roughness: 0.4,
                ..default()
            })),
            Transform::from_xyz(pos.x + i, 2.0, pos.z - 3.5),
            Collider::cuboid(1.5, 2.0, 0.5),
            RigidBody::Fixed,
            Name::new("Warehouse_Shelf"),
            GameEntity,
        ));
        
        // 货架上的箱子
        for y in [1.0, 2.5, 3.8] {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.8, 0.6, 0.6))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: crate_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(pos.x + i + 0.5, y, pos.z - 3.5),
                Name::new("Warehouse_Crate"),
                GameEntity,
            ));
        }
    }
    
    // 中央堆放的大箱子
    for (ox, oz) in [(2.0, 1.0), (2.8, 0.5), (2.0, 2.0)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.2, 1.0, 1.2))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: crate_color,
                perceptual_roughness: 0.85,
                ..default()
            })),
            Transform::from_xyz(pos.x + ox, 0.5, pos.z + oz),
            Collider::cuboid(0.6, 0.5, 0.6),
            RigidBody::Fixed,
            Name::new("Warehouse_BigCrate"),
            GameEntity,
        ));
    }
    
    // 堆叠的箱子
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 0.8, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: crate_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x + 2.3, 1.4, pos.z + 1.3),
        Name::new("Warehouse_StackedCrate"),
        GameEntity,
    ));
    
    // 油桶（左侧）
    for i in 0..3 {
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.4, 1.2))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.2, 0.5, 0.2),
                metallic: 0.7,
                ..default()
            })),
            Transform::from_xyz(pos.x - 6.0 + i as f32 * 1.0, 0.6, pos.z + 2.0),
            Collider::cylinder(0.6, 0.4),
            RigidBody::Fixed,
            Name::new("Warehouse_Barrel"),
            GameEntity,
        ));
    }
    
    // 工作台
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(3.0, 1.0, 1.5))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.4, 0.3),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x - 5.5, 0.5, pos.z - 0.5),
        Collider::cuboid(1.5, 0.5, 0.75),
        RigidBody::Fixed,
        Name::new("Warehouse_Workbench"),
        GameEntity,
    ));
    
    // 灯光
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.95, 0.8),
            intensity: 50000.0,
            range: 20.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(pos.x, height - 0.5, pos.z),
        Name::new("Warehouse_Light"),
        GameEntity,
    ));
}

// 住宅 - 有内部结构
fn spawn_house(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    let wall_color = Color::srgb(0.75, 0.7, 0.6);
    let inner_wall_color = Color::srgb(0.85, 0.82, 0.78);
    let roof_color = Color::srgb(0.6, 0.25, 0.2);
    let floor_color = Color::srgb(0.55, 0.45, 0.35);
    let furniture_color = Color::srgb(0.5, 0.38, 0.28);
    
    let wall_thickness = 0.25;
    let width = 8.0;
    let depth = 8.0;
    let height = 5.0;
    let door_width = 1.4;
    let door_height = 2.4;
    
    // 地板
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width - wall_thickness, 0.15, depth - wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: floor_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, 0.075, pos.z),
        Collider::cuboid((width - wall_thickness) / 2.0, 0.075, (depth - wall_thickness) / 2.0),
        RigidBody::Fixed,
        Name::new("House_Floor"),
        GameEntity,
    ));
    
    // 后墙
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width, height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x, height / 2.0, pos.z - depth / 2.0),
        Collider::cuboid(width / 2.0, height / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("House_BackWall"),
        GameEntity,
    ));
    
    // 前墙左侧
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((width - door_width) / 2.0, height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x - (width + door_width) / 4.0, height / 2.0, pos.z + depth / 2.0),
        Collider::cuboid((width - door_width) / 4.0, height / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("House_FrontWallLeft"),
        GameEntity,
    ));
    
    // 前墙右侧
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((width - door_width) / 2.0, height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x + (width + door_width) / 4.0, height / 2.0, pos.z + depth / 2.0),
        Collider::cuboid((width - door_width) / 4.0, height / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("House_FrontWallRight"),
        GameEntity,
    ));
    
    // 前墙门上方
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(door_width, height - door_height, wall_thickness))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x, door_height + (height - door_height) / 2.0, pos.z + depth / 2.0),
        Collider::cuboid(door_width / 2.0, (height - door_height) / 2.0, wall_thickness / 2.0),
        RigidBody::Fixed,
        Name::new("House_FrontWallTop"),
        GameEntity,
    ));
    
    // 左墙（带窗）
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(wall_thickness, height, depth))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x - width / 2.0, height / 2.0, pos.z),
        Collider::cuboid(wall_thickness / 2.0, height / 2.0, depth / 2.0),
        RigidBody::Fixed,
        Name::new("House_LeftWall"),
        GameEntity,
    ));
    
    // 右墙（带窗）
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(wall_thickness, height, depth))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wall_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x + width / 2.0, height / 2.0, pos.z),
        Collider::cuboid(wall_thickness / 2.0, height / 2.0, depth / 2.0),
        RigidBody::Fixed,
        Name::new("House_RightWall"),
        GameEntity,
    ));
    
    // 窗户
    let window_positions = [
        (width / 2.0 + 0.15, 2.5, 0.0, true),   // 右墙
        (-width / 2.0 - 0.15, 2.5, 0.0, true),  // 左墙
        (2.5, 2.5, depth / 2.0 + 0.15, false),  // 前墙右
        (-2.5, 2.5, depth / 2.0 + 0.15, false), // 前墙左
    ];
    for (wx, wy, wz, is_side) in window_positions {
        let (w, h, d) = if is_side { (0.1, 1.2, 1.2) } else { (1.2, 1.2, 0.1) };
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(w, h, d))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.5, 0.7, 0.9, 0.5),
                alpha_mode: AlphaMode::Blend,
                emissive: LinearRgba::new(0.05, 0.08, 0.12, 1.0),
                ..default()
            })),
            Transform::from_xyz(pos.x + wx, wy, pos.z + wz),
            Name::new("House_Window"),
            GameEntity,
        ));
    }
    
    // 屋顶
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width + 1.0, 0.3, depth + 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: roof_color,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x, height + 0.15, pos.z),
        Name::new("House_Roof"),
        GameEntity,
    ));
    
    // 屋顶斜面（装饰）
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width + 0.5, 0.2, depth / 2.0 + 0.5))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: roof_color,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x, height + 0.8, pos.z - 1.0)
            .with_rotation(Quat::from_rotation_x(-0.3)),
        Name::new("House_RoofSlope1"),
        GameEntity,
    ));
    
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(width + 0.5, 0.2, depth / 2.0 + 0.5))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: roof_color,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x, height + 0.8, pos.z + 1.0)
            .with_rotation(Quat::from_rotation_x(0.3)),
        Name::new("House_RoofSlope2"),
        GameEntity,
    ));
    
    // ==================== 内部家具 ====================
    
    // 桌子
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.8, 0.1, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: furniture_color,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x - 2.0, 0.8, pos.z - 2.5),
        Name::new("House_Table"),
        GameEntity,
    ));
    
    // 桌腿
    for (tx, tz) in [(-0.7, -0.35), (0.7, -0.35), (-0.7, 0.35), (0.7, 0.35)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.08, 0.75, 0.08))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: furniture_color,
                perceptual_roughness: 0.7,
                ..default()
            })),
            Transform::from_xyz(pos.x - 2.0 + tx, 0.375, pos.z - 2.5 + tz),
            Name::new("House_TableLeg"),
            GameEntity,
        ));
    }
    
    // 椅子（2把）
    for chair_offset in [-0.6, 0.6] {
        // 座位
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.5, 0.08, 0.5))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: furniture_color,
                perceptual_roughness: 0.7,
                ..default()
            })),
            Transform::from_xyz(pos.x - 2.0 + chair_offset, 0.5, pos.z - 1.5),
            Collider::cuboid(0.25, 0.04, 0.25),
            RigidBody::Fixed,
            Name::new("House_Chair"),
            GameEntity,
        ));
        // 靠背
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.5, 0.6, 0.08))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: furniture_color,
                perceptual_roughness: 0.7,
                ..default()
            })),
            Transform::from_xyz(pos.x - 2.0 + chair_offset, 0.84, pos.z - 1.2),
            Name::new("House_ChairBack"),
            GameEntity,
        ));
    }
    
    // 床（右侧）
    // 床垫
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.8, 0.3, 2.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.8, 0.75, 0.7),
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(pos.x + 2.5, 0.45, pos.z - 2.0),
        Collider::cuboid(0.9, 0.15, 1.1),
        RigidBody::Fixed,
        Name::new("House_Bed"),
        GameEntity,
    ));
    
    // 床头
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.8, 0.8, 0.15))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: furniture_color,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x + 2.5, 0.7, pos.z - 3.0),
        Name::new("House_Headboard"),
        GameEntity,
    ));
    
    // 枕头
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.5, 0.15, 0.4))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.9, 0.85),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x + 2.5, 0.68, pos.z - 2.6),
        Name::new("House_Pillow"),
        GameEntity,
    ));
    
    // 柜子（后墙）
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.5, 2.0, 0.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: furniture_color,
            perceptual_roughness: 0.6,
            ..default()
        })),
        Transform::from_xyz(pos.x + 0.5, 1.0, pos.z - 3.4),
        Collider::cuboid(0.75, 1.0, 0.3),
        RigidBody::Fixed,
        Name::new("House_Cabinet"),
        GameEntity,
    ));
    
    // 柜子门把手
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.08, 0.2, 0.05))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.7, 0.65, 0.5),
            metallic: 0.8,
            ..default()
        })),
        Transform::from_xyz(pos.x + 0.2, 1.2, pos.z - 3.05),
        Name::new("House_CabinetHandle"),
        GameEntity,
    ));
    
    // 书架
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.5, 1.8, 1.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: furniture_color,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x - 3.4, 0.9, pos.z + 0.5),
        Collider::cuboid(0.25, 0.9, 0.6),
        RigidBody::Fixed,
        Name::new("House_Bookshelf"),
        GameEntity,
    ));
    
    // 书（多本）
    for (i, h) in [(0.3, 0.2), (0.9, 0.25), (1.5, 0.18)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.3, h, 0.15))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.3, 0.2 + i * 0.1, 0.15),
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(pos.x - 3.4, i + 0.15, pos.z + 0.5),
            Name::new("House_Book"),
            GameEntity,
        ));
    }
    
    // 地毯
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.5, 0.02, 2.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.6, 0.3, 0.25),
            perceptual_roughness: 1.0,
            ..default()
        })),
        Transform::from_xyz(pos.x, 0.16, pos.z + 1.0),
        Name::new("House_Carpet"),
        GameEntity,
    ));
    
    // 室内灯光
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.9, 0.7),
            intensity: 30000.0,
            range: 12.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(pos.x, height - 0.5, pos.z),
        Name::new("House_Light"),
        GameEntity,
    ));
}

// 瞭望塔
fn spawn_watchtower(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    let wood_color = Color::srgb(0.45, 0.35, 0.25);
    
    // 四根柱子
    for (dx, dz) in [(-1.5, -1.5), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.4, 8.0, 0.4))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: wood_color,
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_xyz(pos.x + dx, 4.0, pos.z + dz),
            Collider::cuboid(0.2, 4.0, 0.2),
            RigidBody::Fixed,
            Name::new("Watchtower_Pole"),
            GameEntity,
        ));
    }
    
    // 平台
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(5.0, 0.3, 5.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wood_color,
            ..default()
        })),
        Transform::from_xyz(pos.x, 7.0, pos.z),
        Collider::cuboid(2.5, 0.15, 2.5),
        RigidBody::Fixed,
        Name::new("Watchtower_Platform"),
        GameEntity,
    ));
    
    // 护栏
    for (dx, dz, w, d) in [(-2.3, 0.0, 0.2, 5.0), (2.3, 0.0, 0.2, 5.0), (0.0, -2.3, 5.0, 0.2), (0.0, 2.3, 5.0, 0.2)] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(w, 1.2, d))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: wood_color,
                ..default()
            })),
            Transform::from_xyz(pos.x + dx, 7.75, pos.z + dz),
            Name::new("Watchtower_Rail"),
            GameEntity,
        ));
    }
}

// 废弃汽车
fn spawn_vehicle(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    rotation: f32,
) {
    let body_color = Color::srgb(0.35, 0.4, 0.45);
    let rust_color = Color::srgb(0.5, 0.35, 0.25);
    
    // 车身
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.5, 1.5, 2.2))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: body_color,
            metallic: 0.6,
            perceptual_roughness: 0.7,
            ..default()
        })),
        Transform::from_xyz(pos.x, 0.9, pos.z)
            .with_rotation(Quat::from_rotation_y(rotation)),
        Collider::cuboid(2.25, 0.75, 1.1),
        RigidBody::Fixed,
        Name::new("Vehicle_Body"),
        GameEntity,
    ));
    
    // 车顶
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.5, 1.0, 2.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: rust_color,
            metallic: 0.4,
            ..default()
        })),
        Transform::from_xyz(pos.x, 2.0, pos.z)
            .with_rotation(Quat::from_rotation_y(rotation)),
        Collider::cuboid(1.25, 0.5, 1.0),
        RigidBody::Fixed,
        Name::new("Vehicle_Roof"),
        GameEntity,
    ));
    
    // 轮子
    let wheel_positions = [(-1.5, -1.0), (1.5, -1.0), (-1.5, 1.0), (1.5, 1.0)];
    for (wx, wz) in wheel_positions {
        let rotated = Vec3::new(wx, 0.0, wz);
        let rot = Quat::from_rotation_y(rotation);
        let world_offset = rot * rotated;
        
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.4, 0.3))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.15, 0.15, 0.15),
                ..default()
            })),
            Transform::from_xyz(pos.x + world_offset.x, 0.4, pos.z + world_offset.z)
                .with_rotation(Quat::from_rotation_z(PI / 2.0) * rot),
            Name::new("Vehicle_Wheel"),
            GameEntity,
        ));
    }
}

// 沙袋掩体
fn spawn_sandbag_wall(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    rotation: f32,
) {
    let sandbag_color = Color::srgb(0.6, 0.55, 0.4);
    
    // 底层
    for i in 0..4 {
        commands.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.25, 0.8))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: sandbag_color,
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_xyz(pos.x + (i as f32 - 1.5) * 0.6, 0.25, pos.z)
                .with_rotation(Quat::from_rotation_y(rotation) * Quat::from_rotation_z(PI / 2.0)),
            Name::new("Sandbag"),
            GameEntity,
        ));
    }
    
    // 上层（交错放置）
    for i in 0..3 {
        commands.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.25, 0.8))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: sandbag_color,
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_xyz(pos.x + (i as f32 - 1.0) * 0.6, 0.7, pos.z)
                .with_rotation(Quat::from_rotation_y(rotation) * Quat::from_rotation_z(PI / 2.0)),
            Name::new("Sandbag"),
            GameEntity,
        ));
    }
    
    // 碰撞体
    commands.spawn((
        Transform::from_xyz(pos.x, 0.5, pos.z)
            .with_rotation(Quat::from_rotation_y(rotation)),
        Collider::cuboid(1.5, 0.5, 0.4),
        RigidBody::Fixed,
        Name::new("Sandbag_Collider"),
        GameEntity,
    ));
}

// 箱子堆
fn spawn_crate_stack(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    stack_type: usize,
) {
    let crate_colors = [
        Color::srgb(0.55, 0.4, 0.25),
        Color::srgb(0.5, 0.5, 0.45),
        Color::srgb(0.4, 0.45, 0.35),
    ];
    
    let color = crate_colors[stack_type % 3];
    
    // 主箱子
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.8, 1.5, 1.8))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, 0.75, pos.z),
        Collider::cuboid(0.9, 0.75, 0.9),
        RigidBody::Fixed,
        Name::new("Crate_Large"),
        GameEntity,
    ));
    
    // 小箱子堆在上面
    if stack_type > 0 {
        // 创建略暗的颜色
        let srgba = color.to_srgba();
        let darker_color = Color::srgba(srgba.red * 0.9, srgba.green * 0.9, srgba.blue * 0.9, srgba.alpha);
        
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 0.8, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: darker_color,
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(pos.x + 0.2, 1.9, pos.z - 0.2),
            Name::new("Crate_Small"),
            GameEntity,
        ));
    }
}

// 树木
fn spawn_tree(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    variant: usize,
) {
    let trunk_color = Color::srgb(0.35, 0.25, 0.15);
    let leaf_colors = [
        Color::srgb(0.2, 0.5, 0.2),
        Color::srgb(0.25, 0.55, 0.2),
        Color::srgb(0.2, 0.45, 0.25),
    ];
    
    let height = 3.0 + (variant as f32 % 3.0) * 0.5;
    let leaf_size = 2.0 + (variant as f32 % 2.0) * 0.5;
    
    // 树干
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.25, height))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: trunk_color,
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(pos.x, height / 2.0, pos.z),
        Collider::cylinder(height / 2.0, 0.25),
        RigidBody::Fixed,
        Name::new("Tree_Trunk"),
        GameEntity,
    ));
    
    // 树冠（多层球体）
    let leaf_color = leaf_colors[variant % 3];
    for (dy, scale) in [(0.0, 1.0), (0.8, 0.8), (1.4, 0.5)] {
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(leaf_size * scale))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: leaf_color,
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_xyz(pos.x, height + dy, pos.z),
            Name::new("Tree_Leaves"),
            GameEntity,
        ));
    }
}

// 岩石
fn spawn_rock(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    scale: f32,
) {
    let rock_color = Color::srgb(0.45, 0.45, 0.42);
    
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(scale))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: rock_color,
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(pos.x, scale * 0.6, pos.z)
            .with_scale(Vec3::new(1.2, 0.7, 1.0)),
        Collider::ball(scale * 0.8),
        RigidBody::Fixed,
        Name::new("Rock"),
        GameEntity,
    ));
}

// 路灯
fn spawn_street_lamp(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    let metal_color = Color::srgb(0.3, 0.3, 0.35);
    
    // 灯柱
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.12, 5.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: metal_color,
            metallic: 0.8,
            ..default()
        })),
        Transform::from_xyz(pos.x, 2.5, pos.z),
        Collider::cylinder(2.5, 0.12),
        RigidBody::Fixed,
        Name::new("StreetLamp_Pole"),
        GameEntity,
    ));
    
    // 灯头
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.35))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.95, 0.8),
            emissive: LinearRgba::new(2.0, 1.9, 1.5, 1.0),
            ..default()
        })),
        Transform::from_xyz(pos.x, 5.2, pos.z),
        Name::new("StreetLamp_Light"),
        GameEntity,
    ));
    
    // 点光源
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.9, 0.7),
            intensity: 50000.0,
            range: 15.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(pos.x, 5.0, pos.z),
        Name::new("StreetLamp_PointLight"),
        GameEntity,
    ));
}

// 围栏
fn spawn_fence(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    vertical: bool,
) {
    let fence_color = Color::srgb(0.4, 0.35, 0.3);
    let (w, d) = if vertical { (0.15, 8.0) } else { (8.0, 0.15) };
    
    // 围栏板
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(w, 2.0, d))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: fence_color,
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, 1.0, pos.z),
        Collider::cuboid(w / 2.0, 1.0, d / 2.0),
        RigidBody::Fixed,
        Name::new("Fence"),
        GameEntity,
    ));
}

// 道路
fn spawn_road(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    horizontal: bool,
) {
    let road_color = Color::srgb(0.25, 0.25, 0.28);
    let line_color = Color::srgb(0.9, 0.85, 0.6);
    
    let (w, h) = if horizontal { (100.0, 6.0) } else { (6.0, 100.0) };
    
    // 道路主体
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(w, h))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: road_color,
            perceptual_roughness: 0.85,
            ..default()
        })),
        Transform::from_xyz(pos.x, pos.y, pos.z),
        Name::new("Road"),
        GameEntity,
    ));
    
    // 道路中线（虚线）- 增大Y偏移避免Z-fighting
    let line_count = 10;
    for i in 0..line_count {
        let offset = -45.0 + i as f32 * 10.0;
        let (lx, lz, lw, lh) = if horizontal {
            (offset, pos.z, 4.0, 0.2)
        } else {
            (pos.x, offset, 0.2, 4.0)
        };
        
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(lw, lh))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: line_color,
                emissive: LinearRgba::new(0.1, 0.1, 0.05, 1.0),
                ..default()
            })),
            Transform::from_xyz(lx, pos.y + 0.05, lz),
            Name::new("Road_Line"),
            GameEntity,
        ));
    }
}

// 弹坑
fn spawn_crater(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    size: f32,
) {
    // 弹坑边缘（深色泥土）- 使用3D圆柱体避免Z-fighting
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(size, 0.15))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.25, 0.2, 0.15),
            perceptual_roughness: 1.0,
            ..default()
        })),
        Transform::from_xyz(pos.x, -0.05, pos.z),
        Name::new("Crater"),
        GameEntity,
    ));
    
    // 弹坑中心（更深的颜色）
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(size * 0.6, 0.1))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.12, 0.1),
            perceptual_roughness: 1.0,
            ..default()
        })),
        Transform::from_xyz(pos.x, -0.08, pos.z),
        Name::new("Crater_Center"),
        GameEntity,
    ));
}

// 电线杆
fn spawn_power_pole(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    let wood_color = Color::srgb(0.35, 0.28, 0.2);
    
    // 主杆
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.2, 10.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wood_color,
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(pos.x, 5.0, pos.z),
        Collider::cylinder(5.0, 0.2),
        RigidBody::Fixed,
        Name::new("PowerPole_Main"),
        GameEntity,
    ));
    
    // 横梁
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(4.0, 0.15, 0.15))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: wood_color,
            perceptual_roughness: 0.95,
            ..default()
        })),
        Transform::from_xyz(pos.x, 9.5, pos.z),
        Name::new("PowerPole_Cross"),
        GameEntity,
    ));
}

// 草丛
fn spawn_grass_patch(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    let grass_color = Color::srgb(0.3, 0.5, 0.2);
    
    // 多个草叶
    for i in 0..8 {
        let angle = i as f32 * 0.785;
        let offset_x = angle.cos() * 0.3;
        let offset_z = angle.sin() * 0.3;
        let height = 0.4 + (i as f32 % 3.0) * 0.15;
        
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.05, height, 0.02))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: grass_color,
                perceptual_roughness: 0.95,
                alpha_mode: AlphaMode::Mask(0.5),
                ..default()
            })),
            Transform::from_xyz(pos.x + offset_x, height / 2.0, pos.z + offset_z)
                .with_rotation(Quat::from_rotation_y(angle)),
            Name::new("Grass"),
            GameEntity,
        ));
    }
}

// 生成复杂的怪物模型
fn spawn_monster_model(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    monster: Monster,
) {
    // 根据怪物类型设置颜色和尺寸
    let (skin_color, clothes_color, pants_color, eye_color, scale, is_armored) = match monster.monster_type {
        MonsterType::Zombie => (
            Color::srgb(0.5, 0.55, 0.4),    // 苍白绿色皮肤
            Color::srgb(0.3, 0.35, 0.25),   // 破旧衣服
            Color::srgb(0.25, 0.25, 0.22),  // 破旧裤子
            Color::srgb(0.9, 0.2, 0.1),     // 红色眼睛
            1.0,
            false,
        ),
        MonsterType::Runner => (
            Color::srgb(0.7, 0.5, 0.45),    // 苍白皮肤
            Color::srgb(0.5, 0.3, 0.25),    // 红褐色衣服
            Color::srgb(0.3, 0.25, 0.2),    // 深色裤子
            Color::srgb(1.0, 0.9, 0.2),     // 黄色眼睛
            0.9,
            false,
        ),
        MonsterType::Tank => (
            Color::srgb(0.45, 0.4, 0.5),    // 紫灰色皮肤
            Color::srgb(0.25, 0.2, 0.3),    // 深紫衣服
            Color::srgb(0.2, 0.18, 0.25),   // 深色裤子
            Color::srgb(0.9, 0.1, 0.9),     // 紫色眼睛
            1.5,
            true,
        ),
    };
    
    // 主体实体（带物理）
    commands.spawn((
        Transform::from_xyz(pos.x, 1.0 * scale, pos.z),
        GlobalTransform::default(),
        Visibility::default(),
        monster,
        Velocity::default(),
        RigidBody::Dynamic,
        Collider::capsule_y(0.8 * scale, 0.35 * scale),
        LockedAxes::ROTATION_LOCKED,
        GravityScale(1.0),
        Name::new("Monster"),
        GameEntity,
    )).with_children(|parent| {
        // ============== 躯干 ==============
        // 胸部
        parent.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.28 * scale, 0.4 * scale))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: clothes_color,
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.15 * scale, 0.0),
            Name::new("Monster_Chest"),
        ));
        
        // 腹部
        parent.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.22 * scale, 0.25 * scale))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: clothes_color,
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(0.0, -0.2 * scale, 0.0),
            Name::new("Monster_Abdomen"),
        ));
        
        // ============== 头部 ==============
        // 脖子
        parent.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.08 * scale, 0.15 * scale))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: skin_color,
                perceptual_roughness: 0.85,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.5 * scale, 0.0),
            Name::new("Monster_Neck"),
        ));
        
        // 头部主体
        parent.spawn((
            Mesh3d(meshes.add(Sphere::new(0.22 * scale))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: skin_color,
                perceptual_roughness: 0.8,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.75 * scale, 0.0),
            Name::new("Monster_Head"),
        )).with_children(|head| {
            // 脸部（稍微突出）
            head.spawn((
                Mesh3d(meshes.add(Sphere::new(0.12 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_xyz(0.0, -0.02 * scale, 0.12 * scale),
                Name::new("Monster_Face"),
            ));
            
            // 眼睛
            for x in [-0.08 * scale, 0.08 * scale] {
                // 眼眶
                head.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.045 * scale))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.1, 0.1, 0.1),
                        ..default()
                    })),
                    Transform::from_xyz(x, 0.03 * scale, 0.16 * scale),
                    Name::new("Monster_EyeSocket"),
                ));
                // 眼球（发光）
                head.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.035 * scale))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: eye_color,
                        emissive: LinearRgba::new(
                            eye_color.to_srgba().red * 3.0,
                            eye_color.to_srgba().green * 3.0,
                            eye_color.to_srgba().blue * 3.0,
                            1.0
                        ),
                        ..default()
                    })),
                    Transform::from_xyz(x, 0.03 * scale, 0.18 * scale),
                    Name::new("Monster_Eye"),
                ));
            }
            
            // 鼻子
            head.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.03 * scale, 0.05 * scale, 0.04 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.85,
                    ..default()
                })),
                Transform::from_xyz(0.0, -0.02 * scale, 0.2 * scale),
                Name::new("Monster_Nose"),
            ));
            
            // 嘴巴
            head.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.1 * scale, 0.025 * scale, 0.02 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.3, 0.15, 0.15),
                    ..default()
                })),
                Transform::from_xyz(0.0, -0.1 * scale, 0.18 * scale),
                Name::new("Monster_Mouth"),
            ));
            
            // 耳朵
            for x in [-0.2 * scale, 0.2 * scale] {
                head.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.04 * scale))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: skin_color,
                        perceptual_roughness: 0.85,
                        ..default()
                    })),
                    Transform::from_xyz(x, 0.0, 0.0),
                    Name::new("Monster_Ear"),
                ));
            }
        });
        
        // ============== 手臂 ==============
        for (side, x_offset) in [(-1.0, -0.38 * scale), (1.0, 0.38 * scale)] {
            // 肩膀
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.1 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: clothes_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x_offset, 0.35 * scale, 0.0),
                Name::new("Monster_Shoulder"),
            ));
            
            // 上臂
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.07 * scale, 0.25 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: clothes_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x_offset * 1.1, 0.12 * scale, 0.05 * scale)
                    .with_rotation(Quat::from_rotation_z(side * 0.2) * Quat::from_rotation_x(0.4)),
                Name::new("Monster_UpperArm"),
            ));
            
            // 前臂
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.055 * scale, 0.22 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.85,
                    ..default()
                })),
                Transform::from_xyz(x_offset * 1.15, -0.1 * scale, 0.2 * scale)
                    .with_rotation(Quat::from_rotation_x(0.6)),
                Name::new("Monster_Forearm"),
            ));
            
            // 手掌
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.06 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.85,
                    ..default()
                })),
                Transform::from_xyz(x_offset * 1.15, -0.25 * scale, 0.35 * scale),
                Name::new("Monster_Hand"),
            ));
        }
        
        // ============== 腿部 ==============
        for x_offset in [-0.12 * scale, 0.12 * scale] {
            // 髋部
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.1 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x_offset, -0.4 * scale, 0.0),
                Name::new("Monster_Hip"),
            ));
            
            // 大腿
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.09 * scale, 0.3 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x_offset, -0.7 * scale, 0.0),
                Name::new("Monster_Thigh"),
            ));
            
            // 膝盖
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.065 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x_offset, -0.95 * scale, 0.02 * scale),
                Name::new("Monster_Knee"),
            ));
            
            // 小腿
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.065 * scale, 0.28 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x_offset, -1.2 * scale, 0.0),
                Name::new("Monster_Shin"),
            ));
            
            // 脚
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.1 * scale, 0.06 * scale, 0.18 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.15, 0.12, 0.1),
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_xyz(x_offset, -1.5 * scale, 0.04 * scale),
                Name::new("Monster_Foot"),
            ));
        }
        
        // ============== Tank 特殊装甲 ==============
        if is_armored {
            // 护肩
            for x in [-0.5 * scale, 0.5 * scale] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.2 * scale, 0.08 * scale, 0.15 * scale))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.3, 0.25, 0.35),
                        metallic: 0.6,
                        perceptual_roughness: 0.4,
                        ..default()
                    })),
                    Transform::from_xyz(x, 0.45 * scale, 0.0),
                    Name::new("Monster_Pauldron"),
                ));
            }
            
            // 胸甲
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.35 * scale, 0.3 * scale, 0.15 * scale))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.25, 0.2, 0.3),
                    metallic: 0.5,
                    perceptual_roughness: 0.5,
                    ..default()
                })),
                Transform::from_xyz(0.0, 0.15 * scale, 0.18 * scale),
                Name::new("Monster_ChestPlate"),
            ));
        }
        
        // ============== Runner 特殊效果 ==============
        if matches!(monster.monster_type, MonsterType::Runner) {
            // 背部尖刺
            for i in 0..4 {
                let y = 0.0 + i as f32 * 0.12;
                parent.spawn((
                    Mesh3d(meshes.add(Cone::new(0.04 * scale, 0.15 * scale))),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: Color::srgb(0.4, 0.3, 0.25),
                        perceptual_roughness: 0.7,
                        ..default()
                    })),
                    Transform::from_xyz(0.0, y * scale, -0.25 * scale)
                        .with_rotation(Quat::from_rotation_x(-0.5)),
                    Name::new("Monster_Spike"),
                ));
            }
        }
    });
}

fn spawn_pickups(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // 医疗包
    let health_positions = [
        (5.0, 0.5, 5.0),
        (-8.0, 0.5, -12.0),
        (20.0, 0.5, -5.0),
        (-22.0, 0.5, -18.0),
        (30.0, 0.5, 15.0),
    ];
    
    for pos in health_positions {
        spawn_health_pack(commands, meshes, materials, Vec3::new(pos.0, pos.1, pos.2));
    }
    
    // 弹药箱
    let ammo_positions = [
        (-5.0, 0.5, 8.0),
        (12.0, 0.5, -15.0),
        (-15.0, 0.5, 5.0),
        (8.0, 0.5, -25.0),
        (25.0, 0.5, -28.0),
        (-30.0, 0.5, 10.0),
    ];
    
    for pos in ammo_positions {
        spawn_ammo_crate(commands, meshes, materials, Vec3::new(pos.0, pos.1, pos.2));
    }
}

// 医疗包 - 带有红十字标志
fn spawn_health_pack(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    // 主体白色箱子
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.6, 0.4, 0.6))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.95, 0.95),
            emissive: LinearRgba::new(0.1, 0.3, 0.1, 1.0),
            ..default()
        })),
        Transform::from_xyz(pos.x, pos.y, pos.z),
        Pickup { pickup_type: PickupType::HealthPack },
        Name::new("HealthPack"),
        GameEntity,
    )).with_children(|parent| {
        // 红十字 - 横条
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.35, 0.08, 0.02))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.9, 0.15, 0.1),
                emissive: LinearRgba::new(0.5, 0.05, 0.05, 1.0),
                ..default()
            })),
            Transform::from_xyz(0.0, 0.21, 0.0),
        ));
        // 红十字 - 竖条
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.08, 0.08, 0.35))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.9, 0.15, 0.1),
                emissive: LinearRgba::new(0.5, 0.05, 0.05, 1.0),
                ..default()
            })),
            Transform::from_xyz(0.0, 0.21, 0.0),
        ));
    });
}

// 弹药箱 - 军绿色带条纹
fn spawn_ammo_crate(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    // 主体军绿色箱子
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.7, 0.35, 0.45))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.35, 0.4, 0.25),
            metallic: 0.3,
            emissive: LinearRgba::new(0.2, 0.25, 0.1, 1.0),
            ..default()
        })),
        Transform::from_xyz(pos.x, pos.y, pos.z),
        Pickup { pickup_type: PickupType::AmmoCrate },
        Name::new("AmmoCrate"),
        GameEntity,
    )).with_children(|parent| {
        // 黄色条纹
        for i in [-0.15, 0.0, 0.15] {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.72, 0.04, 0.05))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.9, 0.75, 0.2),
                    emissive: LinearRgba::new(0.3, 0.25, 0.05, 1.0),
                    ..default()
                })),
                Transform::from_xyz(0.0, 0.18, i),
            ));
        }
        // 把手
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.3, 0.06, 0.08))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.25, 0.25, 0.25),
                metallic: 0.8,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.2, 0.0),
        ));
    });
}

fn spawn_pickup_item(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    position: (f32, f32, f32),
    pickup_type: PickupType,
) {
    match pickup_type {
        PickupType::HealthPack => spawn_health_pack(commands, meshes, materials, Vec3::new(position.0, position.1, position.2)),
        PickupType::AmmoCrate => spawn_ammo_crate(commands, meshes, materials, Vec3::new(position.0, position.1, position.2)),
        PickupType::SpeedBoost => {
            // 速度提升道具 - 蓝色能量球
            commands.spawn((
                Mesh3d(meshes.add(Sphere::new(0.35))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgba(0.3, 0.5, 0.9, 0.8),
                    emissive: LinearRgba::new(0.2, 0.4, 1.0, 1.0),
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })),
                Transform::from_xyz(position.0, position.1, position.2),
                Pickup { pickup_type },
                Name::new("SpeedBoost"),
                GameEntity,
            ));
        }
    }
}

fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // 颜色定义
    let skin_color = Color::srgb(0.85, 0.70, 0.58);     // 皮肤
    let hair_color = Color::srgb(0.15, 0.12, 0.1);      // 头发
    let clothes_color = Color::srgb(0.22, 0.28, 0.2);   // 军绿色上衣
    let vest_color = Color::srgb(0.18, 0.2, 0.15);      // 战术背心
    let pants_color = Color::srgb(0.25, 0.23, 0.2);     // 迷彩裤
    let boots_color = Color::srgb(0.12, 0.1, 0.08);     // 战术靴
    let gloves_color = Color::srgb(0.18, 0.16, 0.12);   // 战术手套
    let belt_color = Color::srgb(0.2, 0.18, 0.12);      // 腰带
    
    commands.spawn((
        Transform::from_xyz(0.0, 1.5, 10.0),
        GlobalTransform::default(),
        Visibility::default(),
        Collider::capsule_y(0.5, 0.4),
        RigidBody::Dynamic,
        LockedAxes::ROTATION_LOCKED,
        Velocity::default(),
        GravityScale(1.5),
        Damping {
            linear_damping: 0.5,
            angular_damping: 1.0,
        },
        Player::default(),
        CameraController::default(),
        Weapon::rifle(),
        Inventory::new(),
        Name::new("Player"),
        GameEntity,
    )).with_children(|parent| {
        // ============== 第三人称完整身体模型 ==============
        
        // === 头部 ===
        // 头发
        parent.spawn((
            Mesh3d(meshes.add(Sphere::new(0.14))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: hair_color,
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.55, -0.02),
            Name::new("Player_Hair"),
        ));
        
        // 头部
        parent.spawn((
            Mesh3d(meshes.add(Sphere::new(0.13))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: skin_color,
                perceptual_roughness: 0.8,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.48, 0.0),
            Name::new("Player_Head"),
        ));
        
        // 脖子
        parent.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.06, 0.1))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: skin_color,
                perceptual_roughness: 0.8,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.32, 0.0),
            Name::new("Player_Neck"),
        ));
        
        // === 躯干 ===
        // 胸部
        parent.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.22, 0.25))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: clothes_color,
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.1, 0.0),
            Name::new("Player_Chest"),
        ));
        
        // 战术背心
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.32, 0.28, 0.18))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: vest_color,
                perceptual_roughness: 0.85,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.08, 0.04),
            Name::new("Player_Vest"),
        ));
        
        // 背心口袋
        for x in [-0.1, 0.1] {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.08, 0.1, 0.04))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: vest_color,
                    perceptual_roughness: 0.85,
                    ..default()
                })),
                Transform::from_xyz(x, 0.02, 0.14),
                Name::new("Player_VestPouch"),
            ));
        }
        
        // 腹部
        parent.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.18, 0.15))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: clothes_color,
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(0.0, -0.18, 0.0),
            Name::new("Player_Abdomen"),
        ));
        
        // 腰带
        parent.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.2, 0.06))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: belt_color,
                perceptual_roughness: 0.7,
                ..default()
            })),
            Transform::from_xyz(0.0, -0.32, 0.0),
            Name::new("Player_Belt"),
        ));
        
        // === 肩膀和手臂（第三人称） ===
        for (side, x) in [(-1.0, -0.28), (1.0, 0.28)] {
            // 肩膀
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.08))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: clothes_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x, 0.22, 0.0),
                Name::new("Player_Shoulder"),
            ));
            
            // 上臂
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.055, 0.18))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: clothes_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x * 1.1, 0.02, 0.0)
                    .with_rotation(Quat::from_rotation_z(side * 0.15)),
                Name::new("Player_UpperArm"),
            ));
            
            // 前臂
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.045, 0.16))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_xyz(x * 1.15, -0.2, 0.0)
                    .with_rotation(Quat::from_rotation_z(side * 0.1)),
                Name::new("Player_Forearm"),
            ));
            
            // 手
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.04))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: gloves_color,
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                Transform::from_xyz(x * 1.18, -0.38, 0.0),
                Name::new("Player_Hand_3P"),
            ));
        }
        
        // === 腿部 ===
        for x in [-0.1, 0.1] {
            // 髋部
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.08))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x, -0.42, 0.0),
                Name::new("Player_Hip"),
            ));
            
            // 大腿
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.075, 0.25))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x, -0.7, 0.0),
                Name::new("Player_Thigh"),
            ));
            
            // 膝盖护具
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.055))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.15, 0.15, 0.12),
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                Transform::from_xyz(x, -0.95, 0.03),
                Name::new("Player_KneePad"),
            ));
            
            // 小腿
            parent.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.055, 0.22))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: pants_color,
                    perceptual_roughness: 0.9,
                    ..default()
                })),
                Transform::from_xyz(x, -1.18, 0.0),
                Name::new("Player_Shin"),
            ));
            
            // 战术靴
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.1, 0.12, 0.2))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: boots_color,
                    perceptual_roughness: 0.75,
                    ..default()
                })),
                Transform::from_xyz(x, -1.42, 0.03),
                Name::new("Player_Boot"),
            ));
        }
        
        // === 背包 ===
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.25, 0.3, 0.12))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.2, 0.22, 0.18),
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_xyz(0.0, 0.0, -0.2),
            Name::new("Player_Backpack"),
        ));
        
        // ============== 第一人称相机 ==============
        parent.spawn((
            Camera3d::default(),
            Transform::from_xyz(0.0, 0.5, 0.0),
            FirstPersonCamera,
        )).with_children(|camera| {
            // ============== 第一人称手臂（更详细）==============
            
            // 右上臂
            camera.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.045, 0.2))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: clothes_color,
                    perceptual_roughness: 0.85,
                    ..default()
                })),
                Transform::from_xyz(0.35, -0.22, -0.2)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 1.2, 0.0, -0.2)),
                Name::new("Player_Arm_R_Upper_1P"),
            ));
            
            // 右前臂
            camera.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.038, 0.18))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_xyz(0.30, -0.30, -0.45)
                    .with_rotation(Quat::from_rotation_x(0.4)),
                Name::new("Player_Arm_R_Lower_1P"),
            ));
            
            // 右手腕
            camera.spawn((
                Mesh3d(meshes.add(Sphere::new(0.032))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_xyz(0.27, -0.33, -0.55),
                Name::new("Player_Wrist_R"),
            ));
            
            // 右手（手套）
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.06, 0.03, 0.08))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: gloves_color,
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                Transform::from_xyz(0.26, -0.35, -0.58),
                Name::new("Player_Hand_R_1P"),
            ));
            
            // 左上臂
            camera.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.045, 0.18))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: clothes_color,
                    perceptual_roughness: 0.85,
                    ..default()
                })),
                Transform::from_xyz(0.05, -0.25, -0.35)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.8, 0.4, 0.3)),
                Name::new("Player_Arm_L_Upper_1P"),
            ));
            
            // 左前臂
            camera.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.035, 0.16))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: skin_color,
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_xyz(0.08, -0.32, -0.55)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.3, 0.2, 0.0)),
                Name::new("Player_Arm_L_Lower_1P"),
            ));
            
            // 左手
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.055, 0.025, 0.07))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: gloves_color,
                    perceptual_roughness: 0.7,
                    ..default()
                })),
                Transform::from_xyz(0.10, -0.35, -0.68),
                Name::new("Player_Hand_L_1P"),
            ));
            
            // ============== 详细武器模型（M4突击步枪）==============
            
            // 机匣主体
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.045, 0.055, 0.38))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.12, 0.12, 0.12),
                    metallic: 0.95,
                    perceptual_roughness: 0.25,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.28, -0.55),
                Name::new("Weapon_Receiver"),
            ));
            
            // 枪托
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.035, 0.07, 0.18))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.1, 0.1, 0.1),
                    metallic: 0.8,
                    perceptual_roughness: 0.4,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.26, -0.28)
                    .with_rotation(Quat::from_rotation_x(-0.15)),
                Name::new("Weapon_Stock"),
            ));
            
            // 枪托底板
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.04, 0.08, 0.02))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.15, 0.12, 0.1),
                    perceptual_roughness: 0.6,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.24, -0.18),
                Name::new("Weapon_Buttpad"),
            ));
            
            // 护木（枪管护套）
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.04, 0.045, 0.2))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.1, 0.1, 0.1),
                    metallic: 0.9,
                    perceptual_roughness: 0.3,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.275, -0.78),
                Name::new("Weapon_Handguard"),
            ));
            
            // 枪管
            camera.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.012, 0.3))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.08, 0.08, 0.08),
                    metallic: 1.0,
                    perceptual_roughness: 0.15,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.27, -0.95)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                Name::new("Weapon_Barrel"),
            ));
            
            // 消焰器
            camera.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.018, 0.05))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.05, 0.05, 0.05),
                    metallic: 1.0,
                    perceptual_roughness: 0.2,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.27, -1.08)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                Name::new("Weapon_FlashHider"),
            ));
            
            // 弹匣
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.022, 0.14, 0.055))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.1, 0.1, 0.1),
                    metallic: 0.9,
                    perceptual_roughness: 0.35,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.42, -0.52)
                    .with_rotation(Quat::from_rotation_x(0.1)),
                Name::new("Weapon_Magazine"),
            ));
            
            // 导轨
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.025, 0.015, 0.15))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.08, 0.08, 0.08),
                    metallic: 0.95,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.235, -0.55),
                Name::new("Weapon_Rail"),
            ));
            
            // 红点瞄准镜
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.025, 0.035, 0.045))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.1, 0.1, 0.1),
                    metallic: 0.8,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.21, -0.5),
                Name::new("Weapon_RedDot"),
            ));
            
            // 红点瞄准镜镜片
            camera.spawn((
                Mesh3d(meshes.add(Sphere::new(0.012))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgba(1.0, 0.2, 0.2, 0.5),
                    emissive: LinearRgba::new(1.0, 0.1, 0.1, 1.0),
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.2, -0.48),
                Name::new("Weapon_RedDotLens"),
            ));
            
            // 前准星
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.008, 0.025, 0.008))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.08, 0.08, 0.08),
                    metallic: 0.9,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.24, -0.88),
                Name::new("Weapon_FrontSight"),
            ));
            
            // 握把
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.025, 0.08, 0.035))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.06, 0.06, 0.06),
                    perceptual_roughness: 0.6,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.38, -0.48)
                    .with_rotation(Quat::from_rotation_x(0.25)),
                Name::new("Weapon_Grip"),
            ));
            
            // 前握把（垂直握把）
            camera.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.022, 0.055, 0.03))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgb(0.06, 0.06, 0.06),
                    perceptual_roughness: 0.6,
                    ..default()
                })),
                Transform::from_xyz(0.22, -0.33, -0.72),
                Name::new("Weapon_Foregrip"),
            ));
        });
    });
}

fn setup_ui(mut commands: Commands) {
    // HUD 根节点
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        Name::new("HUD"),
        GameEntity,
    )).with_children(|parent| {
        // ==================== 现代准星设计 ====================
        // 准星容器
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::Px(0.0),
                height: Val::Px(0.0),
                ..default()
            },
            Crosshair,
        )).with_children(|crosshair| {
            // 中心点
            crosshair.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-2.0),
                    top: Val::Px(-2.0),
                    width: Val::Px(4.0),
                    height: Val::Px(4.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.9)),
                BorderColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            ));
            // 上
            crosshair.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-1.0),
                    top: Val::Px(-14.0),
                    width: Val::Px(2.0),
                    height: Val::Px(8.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            ));
            // 下
            crosshair.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-1.0),
                    top: Val::Px(6.0),
                    width: Val::Px(2.0),
                    height: Val::Px(8.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            ));
            // 左
            crosshair.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(-14.0),
                    top: Val::Px(-1.0),
                    width: Val::Px(8.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            ));
            // 右
            crosshair.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(6.0),
                    top: Val::Px(-1.0),
                    width: Val::Px(8.0),
                    height: Val::Px(2.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            ));
        });
        
        // ==================== 左下角 - 生命值面板 ====================
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(30.0),
                bottom: Val::Px(30.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            BorderRadius::all(Val::Px(8.0)),
        )).with_children(|panel| {
            // 生命值标签
            panel.spawn((
                Node {
                    margin: UiRect::bottom(Val::Px(4.0)),
                    ..default()
                },
                Text::new("HEALTH"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgba(0.7, 0.7, 0.7, 1.0)),
            ));
            
            // 血量条容器
            panel.spawn((
                Node {
                    width: Val::Px(220.0),
                    height: Val::Px(24.0),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.8)),
                BorderColor(Color::srgba(0.3, 0.3, 0.3, 0.8)),
                BorderRadius::all(Val::Px(4.0)),
            )).with_children(|health_container| {
                // 血量条填充
                health_container.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.85, 0.25, 0.2)),
                    BorderRadius::all(Val::Px(2.0)),
                    HealthBar,
                )).with_children(|bar| {
                    // 血量数值显示在条内
                    bar.spawn((
                        Text::new("100"),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Name::new("HealthText"),
                    ));
                });
            });
        });
        
        // ==================== 右下角 - 弹药面板 ====================
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(30.0),
                bottom: Val::Px(30.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            BorderRadius::all(Val::Px(8.0)),
        )).with_children(|panel| {
            // 武器名称
            panel.spawn((
                Node {
                    margin: UiRect::bottom(Val::Px(4.0)),
                    ..default()
                },
                Text::new("ASSAULT RIFLE"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgba(0.7, 0.7, 0.7, 1.0)),
            ));
            
            // 弹药数量
            panel.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::End,
                    ..default()
                },
            )).with_children(|ammo_row| {
                // 当前弹药
                ammo_row.spawn((
                    Text::new("30"),
                    TextFont {
                        font_size: 36.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    AmmoDisplay,
                ));
                // 分隔符
                ammo_row.spawn((
                    Node {
                        margin: UiRect::horizontal(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new("/"),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                ));
                // 备用弹药
                ammo_row.spawn((
                    Node {
                        margin: UiRect::bottom(Val::Px(4.0)),
                        ..default()
                    },
                    Text::new("999"),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                    Name::new("ReserveAmmo"),
                ));
            });
        });
        
        // ==================== 右上角 - 战斗信息面板 ====================
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(30.0),
                top: Val::Px(30.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                padding: UiRect::all(Val::Px(12.0)),
                min_width: Val::Px(120.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
            BorderRadius::all(Val::Px(8.0)),
        )).with_children(|panel| {
            // 击杀数
            panel.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                },
            )).with_children(|row| {
                row.spawn((
                    Node {
                        margin: UiRect::right(Val::Px(8.0)),
                        ..default()
                    },
                    Text::new("KILLS"),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                ));
                row.spawn((
                    Text::new("0"),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.85, 0.3)),
                    KillCounter,
                ));
            });
            
            // 分隔线
            panel.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(1.0),
                    margin: UiRect::vertical(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.5, 0.5, 0.5, 0.3)),
            ));
            
            // 波次信息简化显示
            panel.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    ..default()
                },
            )).with_children(|row| {
                row.spawn((
                    Node {
                        margin: UiRect::right(Val::Px(8.0)),
                        ..default()
                    },
                    Text::new("WAVE"),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                ));
                row.spawn((
                    Text::new("1"),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.5, 0.8, 1.0, 1.0)),
                    Name::new("WaveNumber"),
                ));
            });
        });
        
        // ==================== 顶部中央 - 波次状态提示 ====================
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(60.0),
                margin: UiRect::left(Val::Px(-150.0)),
                width: Val::Px(300.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(8.0), Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
            BorderRadius::all(Val::Px(20.0)),
        )).with_children(|banner| {
            banner.spawn((
                Text::new("Press SPACE to start Wave 1"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Name::new("WaveInfo"),
            ));
        });
        
        // ==================== 中下方 - 拾取提示 ====================
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                bottom: Val::Px(150.0),
                margin: UiRect::left(Val::Px(-100.0)),
                width: Val::Px(200.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.7)),
            BorderRadius::all(Val::Px(8.0)),
            Visibility::Hidden,
            PickupPrompt,
        )).with_children(|prompt| {
            prompt.spawn((
                Text::new("[E] Pick up"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.9, 0.3)),
                Name::new("PickupText"),
            ));
        });
        
        // ==================== 受伤屏幕特效 ====================
        // 边缘红色渐变（模拟受伤效果）
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.8, 0.0, 0.0, 0.0)),
            DamageFlash,
            Name::new("DamageFlash"),
        ));
    });
}

fn start_game(
    mut wave_system: ResMut<WaveSystem>,
    mut stats: ResMut<GameStats>,
) {
    // 重置波次系统
    wave_system.current_wave = 0;
    wave_system.is_wave_active = false;
    wave_system.monsters_remaining = 0;
    wave_system.monsters_to_spawn = 0;
    
    // 重置统计数据
    stats.total_kills = 0;
    stats.waves_survived = 0;
    stats.damage_dealt = 0.0;
    stats.damage_taken = 0.0;
}

// ============================================================================
// 游戏系统
// ============================================================================

fn player_movement(
    keyboard: Res<ButtonInput<KeyCode>>,
    rapier_context: Query<&RapierContext>,
    mut query: Query<(Entity, &Transform, &mut Velocity, &mut Player, &CameraController)>,
) {
    let Ok(context) = rapier_context.get_single() else { return };
    
    for (entity, transform, mut velocity, mut player, camera) in query.iter_mut() {
        // 使用射线检测判断是否着地
        let ray_origin = transform.translation;
        let ray_dir = Vec3::NEG_Y;
        let max_distance = 1.1; // 玩家高度的一半多一点
        
        // 向下发射射线检测地面
        let grounded = context.cast_ray(
            ray_origin,
            ray_dir,
            max_distance,
            true,
            QueryFilter::default().exclude_collider(entity),
        ).is_some();
        
        player.is_grounded = grounded;
        
        let yaw = camera.yaw;
        let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos()).normalize();
        let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin()).normalize();
        
        let mut move_dir = Vec3::ZERO;
        
        if keyboard.pressed(KeyCode::KeyW) { move_dir += forward; }
        if keyboard.pressed(KeyCode::KeyS) { move_dir -= forward; }
        if keyboard.pressed(KeyCode::KeyA) { move_dir -= right; }
        if keyboard.pressed(KeyCode::KeyD) { move_dir += right; }
        
        if move_dir.length() > 0.0 {
            move_dir = move_dir.normalize();
        }
        
        let speed = if keyboard.pressed(KeyCode::ShiftLeft) {
            PLAYER_SPRINT_SPEED
        } else {
            player.speed
        };
        
        velocity.linvel.x = move_dir.x * speed;
        velocity.linvel.z = move_dir.z * speed;
        
        // 跳跃 - 只有在地面上才能跳
        if keyboard.just_pressed(KeyCode::Space) && player.is_grounded {
            velocity.linvel.y = PLAYER_JUMP_FORCE;
        }
    }
}

fn camera_look(
    mut mouse_motion: EventReader<MouseMotion>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut player_query: Query<(&mut Transform, &mut CameraController), With<Player>>,
    mut camera_query: Query<&mut Transform, (With<FirstPersonCamera>, Without<Player>)>,
    mut windows: Query<&mut Window>,
    inventory_open: Res<InventoryOpen>,
) {
    if inventory_open.0 {
        return;
    }
    
    // 点击左键时锁定鼠标
    if mouse_button.just_pressed(MouseButton::Left) {
        if let Ok(mut window) = windows.get_single_mut() {
            window.cursor_options.grab_mode = CursorGrabMode::Locked;
            window.cursor_options.visible = false;
        }
    }
    
    let mut delta = Vec2::ZERO;
    for event in mouse_motion.read() {
        delta += event.delta;
    }
    
    if delta.length_squared() < 0.0001 {
        return;
    }
    
    for (mut player_transform, mut controller) in player_query.iter_mut() {
        controller.yaw -= delta.x * controller.sensitivity;
        controller.pitch -= delta.y * controller.sensitivity;
        controller.pitch = controller.pitch.clamp(-1.4, 1.4);
        
        // 玩家身体水平旋转 (yaw)
        player_transform.rotation = Quat::from_rotation_y(controller.yaw);
        
        // 相机只做垂直旋转 (pitch)
        for mut cam_transform in camera_query.iter_mut() {
            cam_transform.rotation = Quat::from_rotation_x(controller.pitch);
        }
    }
}

fn player_shoot(
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut player_query: Query<(&Transform, &mut Player, &mut Weapon, &CameraController)>,
    camera_query: Query<&GlobalTransform, With<FirstPersonCamera>>,
    inventory_open: Res<InventoryOpen>,
) {
    if inventory_open.0 {
        return;
    }
    
    for (player_transform, mut player, mut weapon, camera_controller) in player_query.iter_mut() {
        // 换弹
        if keyboard.just_pressed(KeyCode::KeyR) && player.ammo < player.max_ammo {
            player.ammo = player.max_ammo;
            info!("换弹完成!");
        }
        
        // 射击
        if mouse.pressed(MouseButton::Left) {
            let current_time = time.elapsed_secs();
            
            if current_time - weapon.last_shot >= weapon.fire_rate && player.ammo > 0 {
                weapon.last_shot = current_time;
                player.ammo -= weapon.ammo_per_shot;
                
                // 计算射击方向
                if let Ok(cam_global) = camera_query.get_single() {
                    let direction = cam_global.forward().as_vec3();
                    let spawn_pos = cam_global.translation() + direction * 1.0;
                    
                    // 生成子弹
                    commands.spawn((
                        Mesh3d(assets.bullet_mesh.clone()),
                        MeshMaterial3d(assets.bullet_material.clone()),
                        Transform::from_translation(spawn_pos),
                        Bullet {
                            damage: weapon.damage,
                            lifetime: 3.0,
                        },
                        Velocity::linear(direction * BULLET_SPEED),
                        RigidBody::Dynamic,
                        Collider::ball(0.05),
                        GravityScale(0.0),
                        Name::new("Bullet"),
                        GameEntity,
                    ));
                    
                    // 枪口火焰特效
                    let muzzle_pos = cam_global.translation() + direction * 0.8 + Vec3::new(0.2, -0.1, 0.0);
                    commands.spawn((
                        Mesh3d(assets.muzzle_flash_mesh.clone()),
                        MeshMaterial3d(assets.muzzle_flash_material.clone()),
                        Transform::from_translation(muzzle_pos)
                            .with_scale(Vec3::splat(1.0 + rand::random::<f32>() * 0.5)),
                        MuzzleFlash { lifetime: 0.05 },
                        Name::new("MuzzleFlash"),
                        GameEntity,
                    ));
                }
            }
        }
    }
}

/// 特效更新系统
fn effects_system(
    mut commands: Commands,
    time: Res<Time>,
    mut muzzle_flashes: Query<(Entity, &mut MuzzleFlash, &mut Transform)>,
    mut hit_effects: Query<(Entity, &mut HitEffect, &mut Transform), Without<MuzzleFlash>>,
) {
    let delta = time.delta_secs();
    
    // 更新枪口火焰
    for (entity, mut flash, mut transform) in muzzle_flashes.iter_mut() {
        flash.lifetime -= delta;
        // 缩小效果
        transform.scale *= 0.8;
        if flash.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
    
    // 更新击中特效
    for (entity, mut effect, mut transform) in hit_effects.iter_mut() {
        effect.lifetime -= delta;
        // 扩大并淡出效果
        transform.scale *= 1.2;
        if effect.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn bullet_system(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    mut stats: ResMut<GameStats>,
    mut bullets: Query<(Entity, &mut Bullet, &Transform)>,
    mut monsters: Query<(Entity, &mut Monster, &Transform), Without<Bullet>>,
    mut player_query: Query<&mut Player>,
) {
    let delta = time.delta_secs();
    
    for (bullet_entity, mut bullet, bullet_transform) in bullets.iter_mut() {
        bullet.lifetime -= delta;
        
        if bullet.lifetime <= 0.0 {
            commands.entity(bullet_entity).despawn();
            continue;
        }
        
        // 检测与怪物的碰撞
        for (monster_entity, mut monster, monster_transform) in monsters.iter_mut() {
            // 使用圆柱形碰撞检测（忽略Y轴差异，只看水平距离 + 高度范围）
            let bullet_pos = bullet_transform.translation;
            let monster_pos = monster_transform.translation;
            
            // 水平距离
            let horizontal_dist = ((bullet_pos.x - monster_pos.x).powi(2) 
                                 + (bullet_pos.z - monster_pos.z).powi(2)).sqrt();
            
            // 高度差（怪物高度约1.5-2.5，检查子弹是否在怪物身体范围内）
            let height_diff = (bullet_pos.y - monster_pos.y).abs();
            
            // 碰撞检测：水平距离 < 1.2 且 高度差 < 2.0（覆盖整个怪物身体）
            if horizontal_dist < 1.2 && height_diff < 2.0 {
                monster.health -= bullet.damage;
                // 记录造成伤害
                stats.damage_dealt += bullet.damage;
                
                info!("击中怪物! 造成 {} 伤害, 怪物剩余血量: {}", bullet.damage, monster.health);
                
                // 生成击中特效
                commands.spawn((
                    Mesh3d(assets.hit_effect_mesh.clone()),
                    MeshMaterial3d(assets.hit_effect_material.clone()),
                    Transform::from_translation(monster_transform.translation + Vec3::Y * 0.5)
                        .with_scale(Vec3::splat(0.5)),
                    HitEffect { lifetime: 0.15 },
                    Name::new("HitEffect"),
                    GameEntity,
                ));
                
                commands.entity(bullet_entity).despawn();
                
                if monster.health <= 0.0 {
                    // 死亡爆炸特效（更大）
                    commands.spawn((
                        Mesh3d(assets.hit_effect_mesh.clone()),
                        MeshMaterial3d(assets.hit_effect_material.clone()),
                        Transform::from_translation(monster_transform.translation + Vec3::Y * 0.5)
                            .with_scale(Vec3::splat(1.5)),
                        HitEffect { lifetime: 0.3 },
                        Name::new("DeathEffect"),
                        GameEntity,
                    ));
                    
                    // 使用 despawn_recursive 删除怪物及其所有子实体（身体部位）
                    commands.entity(monster_entity).despawn_recursive();
                    
                    info!("怪物已击杀!");
                    
                    // 增加击杀计数
                    if let Ok(mut player) = player_query.get_single_mut() {
                        player.kills += 1;
                    }
                }
                break;
            }
        }
    }
}

fn monster_ai(
    time: Res<Time>,
    player_query: Query<&Transform, With<Player>>,
    mut monsters: Query<(&mut Velocity, &mut Transform, &Monster), Without<Player>>,
) {
    let Ok(player_transform) = player_query.get_single() else { return };
    
    for (mut velocity, mut monster_transform, monster) in monsters.iter_mut() {
        let direction = (player_transform.translation - monster_transform.translation).normalize();
        let distance = player_transform.translation.distance(monster_transform.translation);
        
        // 让怪物面朝玩家
        let target_yaw = (-direction.x).atan2(-direction.z);
        let current_rotation = monster_transform.rotation;
        let target_rotation = Quat::from_rotation_y(target_yaw);
        
        // 平滑旋转
        monster_transform.rotation = current_rotation.slerp(target_rotation, time.delta_secs() * 8.0);
        
        // 如果不在攻击范围内，继续追踪
        if distance > MONSTER_ATTACK_RANGE {
            velocity.linvel.x = direction.x * monster.speed;
            velocity.linvel.z = direction.z * monster.speed;
        } else {
            velocity.linvel.x = 0.0;
            velocity.linvel.z = 0.0;
        }
    }
}

fn monster_attack(
    time: Res<Time>,
    mut damage_flash: ResMut<DamageFlashState>,
    mut stats: ResMut<GameStats>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut monsters: Query<(&Transform, &mut Monster)>,
) {
    let Ok((player_transform, mut player)) = player_query.get_single_mut() else { return };
    
    for (monster_transform, mut monster) in monsters.iter_mut() {
        let distance = player_transform.translation.distance(monster_transform.translation);
        
        if distance <= MONSTER_ATTACK_RANGE {
            let current_time = time.elapsed_secs();
            
            if current_time - monster.last_attack >= monster.attack_cooldown {
                monster.last_attack = current_time;
                player.health -= monster.attack_damage;
                // 记录承受伤害
                stats.damage_taken += monster.attack_damage;
                // 触发受伤闪屏
                damage_flash.intensity = 0.6;
                info!("玩家受到 {} 点伤害! 剩余血量: {}", monster.attack_damage, player.health);
            }
        }
    }
}

/// 受伤闪屏淡出系统
fn damage_flash_system(
    time: Res<Time>,
    mut damage_flash: ResMut<DamageFlashState>,
    mut flash_query: Query<&mut BackgroundColor, With<DamageFlash>>,
) {
    // 淡出
    if damage_flash.intensity > 0.0 {
        damage_flash.intensity -= time.delta_secs() * 3.0;
        damage_flash.intensity = damage_flash.intensity.max(0.0);
    }
    
    // 更新UI
    for mut bg in flash_query.iter_mut() {
        *bg = BackgroundColor(Color::srgba(1.0, 0.0, 0.0, damage_flash.intensity));
    }
}

/// 昼夜循环系统
fn day_night_cycle_system(
    time: Res<Time>,
    mut cycle: ResMut<DayNightCycle>,
    mut ambient: ResMut<AmbientLight>,
    mut sun_query: Query<(&mut DirectionalLight, &mut Transform), With<SunLight>>,
    mut sky_query: Query<&mut MeshMaterial3d<StandardMaterial>, With<SkySphere>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 更新时间
    cycle.time_of_day += time.delta_secs() * cycle.cycle_speed;
    if cycle.time_of_day >= 1.0 {
        cycle.time_of_day -= 1.0;
    }
    
    // 计算太阳角度（0.25=日出, 0.5=正午, 0.75=日落）
    let sun_angle = (cycle.time_of_day - 0.25) * PI * 2.0;
    
    // 判断是白天还是黑夜
    cycle.is_day = cycle.time_of_day >= 0.2 && cycle.time_of_day <= 0.8;
    
    // 计算光照强度 (正午最强，午夜最弱)
    let day_factor = if cycle.is_day {
        // 白天：0.2-0.8 之间，中间0.5最亮
        let dist_from_noon = (cycle.time_of_day - 0.5).abs();
        1.0 - (dist_from_noon * 2.5).min(0.8)
    } else {
        // 夜晚：基础亮度
        0.15
    };
    
    // 计算颜色（日出日落偏橙，正午偏白，夜晚偏蓝）
    let (sun_color, sky_color, ambient_color) = if cycle.time_of_day >= 0.2 && cycle.time_of_day < 0.3 {
        // 日出 - 橙红色
        let t = (cycle.time_of_day - 0.2) * 10.0;
        (
            Color::srgb(1.0, 0.6 + t * 0.3, 0.3 + t * 0.5),
            Color::srgb(0.8, 0.5 + t * 0.2, 0.4 + t * 0.4),
            Color::srgb(0.7, 0.6, 0.5),
        )
    } else if cycle.time_of_day >= 0.3 && cycle.time_of_day < 0.7 {
        // 白天 - 明亮白色
        (
            Color::srgb(1.0, 0.98, 0.92),
            Color::srgb(0.5, 0.75, 1.0),
            Color::srgb(0.9, 0.92, 1.0),
        )
    } else if cycle.time_of_day >= 0.7 && cycle.time_of_day < 0.8 {
        // 日落 - 橙红色
        let t = (0.8 - cycle.time_of_day) * 10.0;
        (
            Color::srgb(1.0, 0.5 + t * 0.4, 0.2 + t * 0.6),
            Color::srgb(0.9, 0.4 + t * 0.3, 0.3 + t * 0.4),
            Color::srgb(0.8, 0.5, 0.4),
        )
    } else {
        // 夜晚 - 蓝色月光
        (
            Color::srgb(0.4, 0.5, 0.7),
            Color::srgb(0.05, 0.08, 0.15),
            Color::srgb(0.2, 0.25, 0.4),
        )
    };
    
    // 更新太阳光
    if let Ok((mut sun_light, mut sun_transform)) = sun_query.get_single_mut() {
        sun_light.illuminance = 20000.0 + day_factor * 80000.0;
        sun_light.color = sun_color;
        
        // 太阳位置随时间变化
        let sun_height = sun_angle.sin().max(-0.2);
        let sun_x = sun_angle.cos();
        *sun_transform = Transform::from_rotation(
            Quat::from_euler(EulerRot::XYZ, -0.3 - sun_height * 0.8, sun_x * 0.5, 0.0)
        );
    }
    
    // 更新环境光
    ambient.color = ambient_color;
    ambient.brightness = 200.0 + day_factor * 800.0;
    
    // 更新天空颜色
    if let Ok(sky_material_handle) = sky_query.get_single_mut() {
        if let Some(sky_mat) = materials.get_mut(sky_material_handle.id()) {
            sky_mat.base_color = sky_color;
            let sky_srgba = sky_color.to_srgba();
            sky_mat.emissive = LinearRgba::new(
                sky_srgba.red * (0.3 + day_factor * 0.5),
                sky_srgba.green * (0.3 + day_factor * 0.5),
                sky_srgba.blue * (0.3 + day_factor * 0.5),
                1.0
            );
        }
    }
}

// ============================================================================
// 缩圈/毒圈系统
// ============================================================================

/// 缩圈主系统 - 控制缩圈计时和进度
fn zone_system(
    time: Res<Time>,
    mut zone: ResMut<ZoneSystem>,
    mut zone_visual: Query<&mut Transform, With<ZoneVisual>>,
) {
    // 初始化第一阶段
    if !zone.phase_started && zone.current_phase == 0 {
        zone.phase_started = true;
        zone.shrink_timer = Timer::from_seconds(ZONE_SHRINK_DELAY, TimerMode::Once);
        
        // 设置第一个目标圈
        let target_radius = MAP_HALF * 0.6;
        let max_offset = MAP_HALF * 0.2;
        zone.target_center = Vec2::new(
            (time.elapsed_secs() * 17.3).sin() * max_offset,
            (time.elapsed_secs() * 23.7).cos() * max_offset,
        );
        zone.target_radius = target_radius;
    }
    
    // 更新计时器
    zone.shrink_timer.tick(time.delta());
    
    if zone.shrink_timer.finished() {
        if !zone.is_shrinking {
            // 开始缩圈
            zone.is_shrinking = true;
            zone.shrink_progress = 0.0;
        } else {
            // 缩圈进行中
            zone.shrink_progress += time.delta_secs() / ZONE_SHRINK_TIME;
            
            if zone.shrink_progress >= 1.0 {
                // 缩圈完成，进入下一阶段
                zone.shrink_progress = 1.0;
                zone.current_center = zone.target_center;
                zone.current_radius = zone.target_radius;
                zone.is_shrinking = false;
                zone.current_phase += 1;
                
                if zone.current_phase < ZONE_PHASES {
                    // 设置下一阶段
                    zone.shrink_timer = Timer::from_seconds(ZONE_SHRINK_DELAY, TimerMode::Once);
                    
                    let shrink_factor = 0.5_f32.powi(zone.current_phase as i32);
                    zone.target_radius = MAP_HALF * 0.3 * shrink_factor;
                    
                    let max_offset = zone.current_radius * 0.3;
                    zone.target_center = zone.current_center + Vec2::new(
                        ((zone.current_phase as f32) * 37.3).sin() * max_offset,
                        ((zone.current_phase as f32) * 41.7).cos() * max_offset,
                    );
                    
                    // 增加毒圈伤害
                    zone.damage_per_second = ZONE_DAMAGE_BASE * (1.0 + zone.current_phase as f32 * 0.5);
                }
            } else {
                // 插值计算当前圈
                let t = zone.shrink_progress;
                let start_center = zone.current_center;
                let start_radius = zone.current_radius;
                
                // 更新视觉效果位置和大小
                if let Ok(mut transform) = zone_visual.get_single_mut() {
                    let current_radius = start_radius + (zone.target_radius - start_radius) * t;
                    let current_center = start_center + (zone.target_center - start_center) * t;
                    
                    transform.translation.x = current_center.x;
                    transform.translation.z = current_center.y;
                    transform.scale = Vec3::splat(current_radius / MAP_HALF);
                }
            }
        }
    }
    
    // 更新视觉效果（非缩圈时）
    if !zone.is_shrinking {
        if let Ok(mut transform) = zone_visual.get_single_mut() {
            transform.translation.x = zone.current_center.x;
            transform.translation.z = zone.current_center.y;
            transform.scale = Vec3::splat(zone.current_radius / MAP_HALF);
        }
    }
}

/// 毒圈伤害系统
fn zone_damage_system(
    time: Res<Time>,
    zone: Res<ZoneSystem>,
    mut damage_flash: ResMut<DamageFlashState>,
    mut player_query: Query<(&Transform, &mut Player)>,
) {
    let Ok((player_transform, mut player)) = player_query.get_single_mut() else { return };
    
    // 计算玩家到圈心的距离
    let player_pos = Vec2::new(player_transform.translation.x, player_transform.translation.z);
    
    // 计算当前有效圈
    let (current_center, current_radius) = if zone.is_shrinking {
        let t = zone.shrink_progress;
        let center = zone.current_center + (zone.target_center - zone.current_center) * t;
        let radius = zone.current_radius + (zone.target_radius - zone.current_radius) * t;
        (center, radius)
    } else {
        (zone.current_center, zone.current_radius)
    };
    
    let distance = player_pos.distance(current_center);
    
    // 玩家在圈外受到伤害
    if distance > current_radius {
        let damage = zone.damage_per_second * time.delta_secs();
        player.health -= damage;
        
        // 轻微受伤闪屏
        damage_flash.intensity = (damage_flash.intensity + 0.05).min(0.3);
    }
}

/// 更新小地图显示
fn update_minimap(
    zone: Res<ZoneSystem>,
    player_query: Query<&Transform, With<Player>>,
    mut minimap_zone_query: Query<&mut Node, (With<MinimapZone>, Without<MinimapPlayer>)>,
    mut minimap_player_query: Query<&mut Node, (With<MinimapPlayer>, Without<MinimapZone>)>,
) {
    let Ok(player_transform) = player_query.get_single() else { return };
    
    // 更新玩家在小地图上的位置
    if let Ok(mut player_node) = minimap_player_query.get_single_mut() {
        let map_scale = 150.0 / MAP_SIZE;  // 小地图大小 / 实际地图大小
        let px = player_transform.translation.x * map_scale + 75.0;
        let pz = player_transform.translation.z * map_scale + 75.0;
        
        player_node.left = Val::Px(px.clamp(0.0, 150.0));
        player_node.top = Val::Px(pz.clamp(0.0, 150.0));
    }
    
    // 更新安全区圆圈
    if let Ok(mut zone_node) = minimap_zone_query.get_single_mut() {
        let map_scale = 150.0 / MAP_SIZE;
        let zone_size = zone.current_radius * 2.0 * map_scale;
        let zone_x = zone.current_center.x * map_scale + 75.0 - zone_size / 2.0;
        let zone_y = zone.current_center.y * map_scale + 75.0 - zone_size / 2.0;
        
        zone_node.width = Val::Px(zone_size);
        zone_node.height = Val::Px(zone_size);
        zone_node.left = Val::Px(zone_x);
        zone_node.top = Val::Px(zone_y);
    }
}

// ============================================================================
// 地形生成函数
// ============================================================================

/// 生成毒圈视觉效果
fn spawn_zone_visual(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // 毒圈墙壁（环形）- 用透明圆柱表示
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(MAP_HALF, 100.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.2, 0.5, 1.0, 0.15),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            double_sided: true,
            ..default()
        })),
        Transform::from_xyz(0.0, 50.0, 0.0),
        Name::new("ZoneVisual"),
        ZoneVisual,
        GameEntity,
    ));
}

/// 生成地形特征（山丘、陡坡、梯子）
fn spawn_terrain_features(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // ==================== 山丘 ====================
    let hill_positions = [
        (Vec3::new(-400.0, 0.0, 300.0), 80.0, 25.0),
        (Vec3::new(400.0, 0.0, -300.0), 60.0, 20.0),
        (Vec3::new(-200.0, 0.0, -500.0), 70.0, 22.0),
        (Vec3::new(300.0, 0.0, 500.0), 55.0, 18.0),
        (Vec3::new(-700.0, 0.0, -200.0), 90.0, 30.0),
        (Vec3::new(700.0, 0.0, 200.0), 85.0, 28.0),
        (Vec3::new(-500.0, 0.0, 600.0), 65.0, 20.0),
        (Vec3::new(500.0, 0.0, -600.0), 75.0, 24.0),
    ];
    
    for (pos, radius, height) in hill_positions {
        spawn_hill(commands, meshes, materials, pos, radius, height);
    }
    
    // ==================== 陡坡/斜坡 ====================
    let slope_positions = [
        (Vec3::new(-300.0, 0.0, 100.0), 0.0),
        (Vec3::new(300.0, 0.0, -100.0), PI / 2.0),
        (Vec3::new(100.0, 0.0, 400.0), PI / 4.0),
        (Vec3::new(-100.0, 0.0, -400.0), -PI / 4.0),
        (Vec3::new(-600.0, 0.0, -400.0), PI / 3.0),
        (Vec3::new(600.0, 0.0, 400.0), -PI / 3.0),
    ];
    
    for (pos, rotation) in slope_positions {
        spawn_slope(commands, meshes, materials, pos, rotation);
    }
    
    // ==================== 梯子 ====================
    let ladder_positions = [
        (Vec3::new(30.0, 0.0, -35.0), 8.0),   // 中心区域仓库
        (Vec3::new(-30.0, 0.0, -25.0), 6.0),  // 房屋旁
        (Vec3::new(40.0, 0.0, 25.0), 10.0),   // 瞭望塔
        (Vec3::new(-600.0, 0.0, -600.0), 8.0),
        (Vec3::new(600.0, 0.0, -600.0), 8.0),
        (Vec3::new(-600.0, 0.0, 600.0), 8.0),
        (Vec3::new(600.0, 0.0, 600.0), 8.0),
    ];
    
    for (pos, height) in ladder_positions {
        spawn_ladder(commands, meshes, materials, pos, height);
    }
}

/// 生成额外的城镇
fn spawn_additional_towns(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    // 四个角落的城镇
    let town_centers = [
        Vec3::new(-600.0, 0.0, -600.0),
        Vec3::new(600.0, 0.0, -600.0),
        Vec3::new(-600.0, 0.0, 600.0),
        Vec3::new(600.0, 0.0, 600.0),
    ];
    
    for center in town_centers {
        // 每个城镇有1个仓库和3-4个房屋
        spawn_warehouse(commands, meshes, materials, center);
        spawn_house(commands, meshes, materials, center + Vec3::new(-40.0, 0.0, -30.0));
        spawn_house(commands, meshes, materials, center + Vec3::new(40.0, 0.0, -30.0));
        spawn_house(commands, meshes, materials, center + Vec3::new(-40.0, 0.0, 30.0));
        spawn_house(commands, meshes, materials, center + Vec3::new(40.0, 0.0, 30.0));
        spawn_watchtower(commands, meshes, materials, center + Vec3::new(60.0, 0.0, 60.0));
    }
    
    // 边缘小村庄
    let village_centers = [
        Vec3::new(0.0, 0.0, -800.0),
        Vec3::new(0.0, 0.0, 800.0),
        Vec3::new(-800.0, 0.0, 0.0),
        Vec3::new(800.0, 0.0, 0.0),
    ];
    
    for center in village_centers {
        spawn_house(commands, meshes, materials, center);
        spawn_house(commands, meshes, materials, center + Vec3::new(-20.0, 0.0, 15.0));
        spawn_house(commands, meshes, materials, center + Vec3::new(20.0, 0.0, 15.0));
    }
    
    // 散落的车辆和物资
    let vehicle_positions = [
        (Vec3::new(-300.0, 0.0, -300.0), 0.5),
        (Vec3::new(300.0, 0.0, 300.0), -0.3),
        (Vec3::new(-500.0, 0.0, 200.0), 1.2),
        (Vec3::new(500.0, 0.0, -200.0), -0.8),
        (Vec3::new(0.0, 0.0, 500.0), 0.1),
        (Vec3::new(0.0, 0.0, -500.0), 2.1),
    ];
    
    for (pos, rot) in vehicle_positions {
        spawn_vehicle(commands, meshes, materials, pos, rot);
    }
}

/// 生成山丘
fn spawn_hill(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    radius: f32,
    height: f32,
) {
    // 用多个层叠的圆柱体模拟山丘
    let layers = 6;
    for i in 0..layers {
        let t = i as f32 / layers as f32;
        let layer_radius = radius * (1.0 - t * 0.7);
        let layer_height = height / layers as f32;
        let y = pos.y + i as f32 * layer_height + layer_height / 2.0;
        
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(layer_radius, layer_height))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.35 - t * 0.1, 0.45 - t * 0.1, 0.25),
                perceptual_roughness: 0.95,
                ..default()
            })),
            Transform::from_xyz(pos.x, y, pos.z),
            Collider::cylinder(layer_height / 2.0, layer_radius),
            RigidBody::Fixed,
            Name::new("Hill"),
            GameEntity,
        ));
    }
    
    // 山顶平台
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(radius * 0.4, 1.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.4, 0.2),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, pos.y + height + 0.5, pos.z),
        Collider::cylinder(0.5, radius * 0.4),
        RigidBody::Fixed,
        Name::new("HillTop"),
        GameEntity,
    ));
}

/// 生成斜坡
fn spawn_slope(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    rotation: f32,
) {
    let slope_length = 25.0;
    let slope_width = 6.0;
    let slope_height = 8.0;
    
    // 斜坡主体
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(slope_width, 0.4, slope_length))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.45, 0.35),
            perceptual_roughness: 0.9,
            ..default()
        })),
        Transform::from_xyz(pos.x, pos.y + slope_height / 2.0, pos.z)
            .with_rotation(Quat::from_euler(EulerRot::YXZ, rotation, 0.32, 0.0)),
        Collider::cuboid(slope_width / 2.0, 0.2, slope_length / 2.0),
        RigidBody::Fixed,
        Name::new("Slope"),
        GameEntity,
    ));
    
    // 斜坡护栏
    for side in [-1.0, 1.0] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.2, 0.8, slope_length))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.4, 0.35, 0.25),
                ..default()
            })),
            Transform::from_xyz(
                pos.x + side * (slope_width / 2.0) * rotation.cos(),
                pos.y + slope_height / 2.0 + 0.4,
                pos.z + side * (slope_width / 2.0) * rotation.sin()
            ).with_rotation(Quat::from_euler(EulerRot::YXZ, rotation, 0.32, 0.0)),
            Name::new("SlopeRail"),
            GameEntity,
        ));
    }
}

/// 生成梯子
fn spawn_ladder(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
    height: f32,
) {
    let ladder_color = Color::srgb(0.5, 0.4, 0.3);
    let rung_count = (height / 0.4) as i32;
    
    // 梯子侧边
    for side in [-0.25, 0.25] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.08, height, 0.08))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: ladder_color,
                perceptual_roughness: 0.8,
                ..default()
            })),
            Transform::from_xyz(pos.x + side, pos.y + height / 2.0, pos.z),
            Name::new("LadderSide"),
            GameEntity,
        ));
    }
    
    // 梯子横档
    for i in 0..rung_count {
        let y = pos.y + 0.2 + i as f32 * 0.4;
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.4, 0.06, 0.06))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: ladder_color,
                perceptual_roughness: 0.8,
                ..default()
            })),
            Transform::from_xyz(pos.x, y, pos.z),
            Name::new("LadderRung"),
            GameEntity,
        ));
    }
    
    // 梯子碰撞区域（用于攀爬检测）
    commands.spawn((
        Transform::from_xyz(pos.x, pos.y + height / 2.0, pos.z),
        Collider::cuboid(0.3, height / 2.0, 0.2),
        Sensor,
        Name::new("LadderTrigger"),
        Ladder { height },
        GameEntity,
    ));
}

/// 梯子组件
#[derive(Component)]
pub struct Ladder {
    pub height: f32,
}

fn pickup_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&Transform, &mut Player, &mut Inventory)>,
    pickups: Query<(Entity, &Transform, &Pickup)>,
) {
    if !keyboard.just_pressed(KeyCode::KeyE) {
        return;
    }
    
    let Ok((player_transform, mut player, mut _inventory)) = player_query.get_single_mut() else { return };
    
    for (pickup_entity, pickup_transform, pickup) in pickups.iter() {
        // 使用水平距离检测（忽略Y轴高度差）
        let player_pos = player_transform.translation;
        let pickup_pos = pickup_transform.translation;
        let horizontal_dist = ((player_pos.x - pickup_pos.x).powi(2) 
                             + (player_pos.z - pickup_pos.z).powi(2)).sqrt();
        
        if horizontal_dist <= PICKUP_RANGE {
            match pickup.pickup_type {
                PickupType::HealthPack => {
                    player.health = (player.health + 50.0).min(player.max_health);
                    info!("拾取医疗包! 血量: {}", player.health);
                }
                PickupType::AmmoCrate => {
                    player.ammo += 30;
                    info!("拾取弹药箱! 弹药: {}", player.ammo);
                }
                PickupType::SpeedBoost => {
                    player.speed = PLAYER_SPEED * 1.5;
                    info!("拾取速度提升!");
                }
            }
            
            // 使用 despawn_recursive 删除拾取物及其子实体
            commands.entity(pickup_entity).despawn_recursive();
            break;
        }
    }
}

/// 更新拾取提示显示
fn update_pickup_prompt(
    player_query: Query<&Transform, With<Player>>,
    pickups: Query<(&Transform, &Pickup)>,
    mut prompt_query: Query<(&mut Visibility, &Children), With<PickupPrompt>>,
    mut text_query: Query<&mut Text>,
) {
    let Ok(player_transform) = player_query.get_single() else { return };
    let Ok((mut visibility, children)) = prompt_query.get_single_mut() else { return };
    
    let player_pos = player_transform.translation;
    
    // 检查是否有可拾取的物品在范围内
    let mut nearest_pickup: Option<(&Pickup, f32)> = None;
    
    for (pickup_transform, pickup) in pickups.iter() {
        let pickup_pos = pickup_transform.translation;
        let horizontal_dist = ((player_pos.x - pickup_pos.x).powi(2) 
                             + (player_pos.z - pickup_pos.z).powi(2)).sqrt();
        
        if horizontal_dist <= PICKUP_RANGE {
            if nearest_pickup.is_none() || horizontal_dist < nearest_pickup.unwrap().1 {
                nearest_pickup = Some((pickup, horizontal_dist));
            }
        }
    }
    
    if let Some((pickup, _)) = nearest_pickup {
        *visibility = Visibility::Visible;
        
        // 更新提示文字
        let pickup_name = match pickup.pickup_type {
            PickupType::HealthPack => "[E] Health Pack (+50 HP)",
            PickupType::AmmoCrate => "[E] Ammo Crate (+30)",
            PickupType::SpeedBoost => "[E] Speed Boost",
        };
        
        for &child in children.iter() {
            if let Ok(mut text) = text_query.get_mut(child) {
                **text = pickup_name.to_string();
            }
        }
    } else {
        *visibility = Visibility::Hidden;
    }
}

fn wave_system(
    mut commands: Commands,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut wave: ResMut<WaveSystem>,
    assets: Res<GameAssets>,
    monsters: Query<Entity, With<Monster>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let monster_count = monsters.iter().count() as u32;
    
    // 开始新波次
    if !wave.is_wave_active && keyboard.just_pressed(KeyCode::Space) {
        wave.current_wave += 1;
        wave.monsters_to_spawn = 3 + wave.current_wave * 2;
        wave.monsters_remaining = wave.monsters_to_spawn;
        wave.is_wave_active = true;
        wave.spawn_timer.reset();
        info!("=== 第 {} 波开始! 怪物数量: {} ===", wave.current_wave, wave.monsters_to_spawn);
    }
    
    // 生成怪物
    if wave.is_wave_active && wave.monsters_to_spawn > 0 {
        wave.spawn_timer.tick(time.delta());
        
        if wave.spawn_timer.just_finished() {
            // 随机位置生成
            let angle = rand::random::<f32>() * PI * 2.0;
            let radius = 30.0 + rand::random::<f32>() * 20.0;
            let x = angle.cos() * radius;
            let z = angle.sin() * radius;
            
            // 根据波次决定怪物类型
            let monster = if wave.current_wave >= 5 && rand::random::<f32>() < 0.2 {
                Monster::tank()
            } else if wave.current_wave >= 3 && rand::random::<f32>() < 0.3 {
                Monster::runner()
            } else {
                Monster::zombie()
            };
            
            // 生成复杂怪物模型
            spawn_monster_model(&mut commands, &mut meshes, &mut materials, Vec3::new(x, 0.0, z), monster);
            
            wave.monsters_to_spawn -= 1;
        }
    }
    
    // 检查波次结束
    if wave.is_wave_active && wave.monsters_to_spawn == 0 && monster_count == 0 {
        wave.is_wave_active = false;
        info!("=== 第 {} 波完成! ===", wave.current_wave);
    }
}

fn check_player_death(
    player_query: Query<&Player>,
    wave: Res<WaveSystem>,
    mut stats: ResMut<GameStats>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if let Ok(player) = player_query.get_single() {
        if player.health <= 0.0 {
            // 保存统计数据
            stats.total_kills = player.kills;
            stats.waves_survived = wave.current_wave;
            info!("游戏结束! 总击杀: {}, 存活波次: {}", player.kills, wave.current_wave);
            next_state.set(GameState::GameOver);
        }
    }
}

// ============================================================================
// UI 系统
// ============================================================================

fn update_hud(
    player_query: Query<&Player>,
    mut health_bar: Query<(&mut Node, &mut BackgroundColor), With<HealthBar>>,
    mut ammo_display: Query<&mut Text, (With<AmmoDisplay>, Without<KillCounter>)>,
    mut kill_counter: Query<&mut Text, (With<KillCounter>, Without<AmmoDisplay>)>,
) {
    let Ok(player) = player_query.get_single() else { return };
    
    // 更新血量条
    if let Ok((mut health_node, mut health_color)) = health_bar.get_single_mut() {
        let health_percent = (player.health / player.max_health * 100.0).clamp(0.0, 100.0);
        health_node.width = Val::Percent(health_percent);
        
        // 根据血量变化颜色
        if health_percent > 60.0 {
            *health_color = BackgroundColor(Color::srgb(0.2, 0.75, 0.3)); // 绿色
        } else if health_percent > 30.0 {
            *health_color = BackgroundColor(Color::srgb(0.9, 0.7, 0.2)); // 黄色
        } else {
            *health_color = BackgroundColor(Color::srgb(0.85, 0.25, 0.2)); // 红色
        }
    }
    
    // 更新弹药（只显示当前弹药数）
    if let Ok(mut ammo_text) = ammo_display.get_single_mut() {
        **ammo_text = format!("{}", player.ammo);
    }
    
    // 更新击杀（只显示数字）
    if let Ok(mut kill_text) = kill_counter.get_single_mut() {
        **kill_text = format!("{}", player.kills);
    }
}

fn update_wave_ui(
    wave: Res<WaveSystem>,
    monsters: Query<Entity, With<Monster>>,
    mut wave_info: Query<&mut Text, With<Name>>,
) {
    let monster_count = monsters.iter().count();
    
    for mut text in wave_info.iter_mut() {
        // 更新波次信息横幅
        if text.0.contains("SPACE") || text.0.contains("Wave") || text.0.contains("Enemies") {
            if !wave.is_wave_active && wave.current_wave == 0 {
                **text = format!("Press SPACE to start Wave 1");
            } else if !wave.is_wave_active {
                **text = format!("Wave {} complete! Press SPACE for Wave {}", wave.current_wave, wave.current_wave + 1);
            } else {
                **text = format!("Wave {} - Enemies: {}", wave.current_wave, monster_count);
            }
        }
        // 更新右上角波次数字
        else if text.0.len() <= 2 && text.0.chars().all(|c| c.is_ascii_digit()) && wave.current_wave > 0 {
            **text = format!("{}", wave.current_wave);
        }
    }
}

fn toggle_inventory(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut inventory_open: ResMut<InventoryOpen>,
    mut windows: Query<&mut Window>,
) {
    if keyboard.just_pressed(KeyCode::Tab) {
        inventory_open.0 = !inventory_open.0;
        
        if let Ok(mut window) = windows.get_single_mut() {
            if inventory_open.0 {
                window.cursor_options.grab_mode = CursorGrabMode::None;
                window.cursor_options.visible = true;
            } else {
                window.cursor_options.grab_mode = CursorGrabMode::Locked;
                window.cursor_options.visible = false;
            }
        }
    }
}

fn handle_global_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut exit: EventWriter<AppExit>,
    mut windows: Query<&mut Window>,
    state: Res<State<GameState>>,
) {
    // ESC 退出只在游戏中生效
    if keyboard.just_pressed(KeyCode::Escape) && *state.get() == GameState::Playing {
        if let Ok(mut window) = windows.get_single_mut() {
            window.cursor_options.grab_mode = CursorGrabMode::None;
            window.cursor_options.visible = true;
        }
        exit.send(AppExit::Success);
    }
}

// ============================================================================
// 主菜单系统
// ============================================================================

fn setup_main_menu(
    mut commands: Commands,
    mut windows: Query<&mut Window>,
) {
    // 显示鼠标
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }
    
    // 主菜单背景相机
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainMenuUI,
    ));
    
    // 环境光
    commands.spawn((
        DirectionalLight {
            illuminance: 15000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, 0.3, 0.0)),
        MainMenuUI,
    ));
    
    // 主菜单UI - 全屏背景
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        MainMenuUI,
    )).with_children(|root| {
        // 左侧渐变遮罩
        root.spawn((
            Node {
                width: Val::Percent(55.0),
                height: Val::Percent(100.0),
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::left(Val::Px(80.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.02, 0.05, 0.92)),
        )).with_children(|left_panel| {
            // 游戏Logo/标题区域
            left_panel.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    margin: UiRect::bottom(Val::Px(20.0)),
                    ..default()
                },
            )).with_children(|logo_area| {
                // 小标签
                logo_area.spawn((
                    Text::new("TACTICAL SHOOTER"),
                    TextFont {
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.9, 0.6, 0.2)),
                    Node {
                        margin: UiRect::bottom(Val::Px(8.0)),
                        ..default()
                    },
                ));
                
                // 主标题
                logo_area.spawn((
                    Text::new("PUBG LITE"),
                    TextFont {
                        font_size: 72.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.85, 0.3)),
                ));
                
                // 副标题
                logo_area.spawn((
                    Text::new("MONSTER HUNT MODE"),
                    TextFont {
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.7, 0.7, 0.75)),
                    Node {
                        margin: UiRect::top(Val::Px(8.0)),
                        ..default()
                    },
                ));
            });
            
            // 分隔线
            left_panel.spawn((
                Node {
                    width: Val::Px(60.0),
                    height: Val::Px(3.0),
                    margin: UiRect::new(Val::Px(0.0), Val::Px(0.0), Val::Px(30.0), Val::Px(30.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.9, 0.6, 0.2)),
            ));
            
            // 开始按钮
            left_panel.spawn((
                Node {
                    width: Val::Px(280.0),
                    height: Val::Px(56.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(Val::Px(16.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.85, 0.55, 0.15)),
                StartButton,
                Button,
            )).with_children(|btn| {
                btn.spawn((
                    Text::new("> START GAME"),
                    TextFont {
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.1, 0.05, 0.0)),
                ));
            });
            
            // 退出按钮
            left_panel.spawn((
                Node {
                    width: Val::Px(280.0),
                    height: Val::Px(48.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)),
                BorderColor(Color::srgb(0.4, 0.4, 0.45)),
                Button,
            )).with_children(|btn| {
                btn.spawn((
                    Text::new("EXIT GAME"),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.6, 0.6, 0.65)),
                ));
            });
        });
        
        // 右下角版本信息
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0),
                bottom: Val::Px(20.0),
                ..default()
            },
            Text::new("v0.1.0  |  Bevy Engine"),
            TextFont {
                font_size: 12.0,
                ..default()
            },
            TextColor(Color::srgb(0.3, 0.3, 0.35)),
        ));
        
        // 右下角操作提示
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(20.0),
                bottom: Val::Px(45.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::End,
                ..default()
            },
        )).with_children(|tips| {
            tips.spawn((
                Text::new("[ SPACE ] Quick Start"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.45, 0.45, 0.5)),
            ));
        });
        
        // 左下角控制说明
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(80.0),
                bottom: Val::Px(40.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(30.0),
                ..default()
            },
        )).with_children(|controls| {
            let control_items = [
                ("W A S D", "Move"),
                ("Mouse", "Aim"),
                ("LMB", "Shoot"),
                ("Space", "Jump"),
                ("R", "Reload"),
            ];
            
            for (key, action) in control_items {
                controls.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    ..default()
                }).with_children(|item| {
                    item.spawn((
                        Text::new(key),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.6, 0.55, 0.4)),
                    ));
                    item.spawn((
                        Text::new(action),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.4, 0.4, 0.45)),
                    ));
                });
            }
        });
    });
}

fn main_menu_system(
    mut next_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<StartButton>)
    >,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    // 按钮交互
    for (interaction, mut bg_color) in interaction_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                next_state.set(GameState::Playing);
            }
            Interaction::Hovered => {
                *bg_color = BackgroundColor(Color::srgb(0.95, 0.65, 0.2));
            }
            Interaction::None => {
                *bg_color = BackgroundColor(Color::srgb(0.85, 0.55, 0.15));
            }
        }
    }
    
    // 空格开始
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Playing);
    }
}

fn cleanup_main_menu(
    mut commands: Commands,
    query: Query<Entity, With<MainMenuUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

// ============================================================================
// 游戏结束/结算系统
// ============================================================================

fn setup_game_over(
    mut commands: Commands,
    stats: Res<GameStats>,
    mut windows: Query<&mut Window>,
) {
    // 显示鼠标
    if let Ok(mut window) = windows.get_single_mut() {
        window.cursor_options.grab_mode = CursorGrabMode::None;
        window.cursor_options.visible = true;
    }
    
    // 添加相机用于渲染UI
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y),
        GameOverUI,
    ));
    
    // 结算UI - 深色半透明背景
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.02, 0.05, 0.92)),
        GameOverUI,
    )).with_children(|parent| {
        // =============== 主卡片容器 ===============
        parent.spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(40.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.08, 0.12, 0.95)),
            BorderColor(Color::srgba(0.3, 0.3, 0.4, 0.5)),
            BorderRadius::all(Val::Px(16.0)),
        )).with_children(|card| {
            // 游戏结束标题
            card.spawn((
                Text::new("MISSION FAILED"),
                TextFont {
                    font_size: 52.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.25, 0.2)),
                Node {
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                },
                AnimatedText { timer: 0.0, target_scale: 1.0 },
            ));
            
            // 副标题
            card.spawn((
                Text::new("You have been eliminated"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                Node {
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
            ));
            
            // 分隔线
            card.spawn((
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(1.0),
                    margin: UiRect::bottom(Val::Px(25.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.4, 0.4, 0.5, 0.3)),
            ));
            
            // =============== 统计信息区 ===============
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceEvenly,
                    width: Val::Px(400.0),
                    margin: UiRect::bottom(Val::Px(30.0)),
                    ..default()
                },
                GameOverStats,
            )).with_children(|stats_row| {
                // 击杀统计卡片
                stats_row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(16.0)),
                        margin: UiRect::horizontal(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.15, 0.15, 0.2, 0.8)),
                    BorderRadius::all(Val::Px(8.0)),
                )).with_children(|stat_card| {
                    stat_card.spawn((
                        Text::new("💀"),
                        TextFont { font_size: 28.0, ..default() },
                        TextColor(Color::WHITE),
                    ));
                    stat_card.spawn((
                        Text::new(format!("{}", stats.total_kills)),
                        TextFont { font_size: 36.0, ..default() },
                        TextColor(Color::srgb(1.0, 0.85, 0.3)),
                        Node { margin: UiRect::vertical(Val::Px(4.0)), ..default() },
                    ));
                    stat_card.spawn((
                        Text::new("KILLS"),
                        TextFont { font_size: 12.0, ..default() },
                        TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                    ));
                });
                
                // 波次统计卡片
                stats_row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::all(Val::Px(16.0)),
                        margin: UiRect::horizontal(Val::Px(8.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.15, 0.15, 0.2, 0.8)),
                    BorderRadius::all(Val::Px(8.0)),
                )).with_children(|stat_card| {
                    stat_card.spawn((
                        Text::new("~"),
                        TextFont { font_size: 28.0, ..default() },
                        TextColor(Color::WHITE),
                    ));
                    stat_card.spawn((
                        Text::new(format!("{}", stats.waves_survived)),
                        TextFont { font_size: 36.0, ..default() },
                        TextColor(Color::srgb(0.4, 0.8, 1.0)),
                        Node { margin: UiRect::vertical(Val::Px(4.0)), ..default() },
                    ));
                    stat_card.spawn((
                        Text::new("WAVES"),
                        TextFont { font_size: 12.0, ..default() },
                        TextColor(Color::srgba(0.6, 0.6, 0.6, 1.0)),
                    ));
                });
            });
            
            // =============== 详细伤害统计 ===============
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    width: Val::Px(320.0),
                    margin: UiRect::bottom(Val::Px(8.0)),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    ..default()
                },
            )).with_children(|row| {
                row.spawn((
                    Text::new("Damage Dealt"),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgba(0.7, 0.7, 0.7, 1.0)),
                ));
                row.spawn((
                    Text::new(format!("{:.0}", stats.damage_dealt)),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(1.0, 0.6, 0.3)),
                ));
            });
            
            card.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    width: Val::Px(320.0),
                    margin: UiRect::bottom(Val::Px(30.0)),
                    padding: UiRect::horizontal(Val::Px(16.0)),
                    ..default()
                },
            )).with_children(|row| {
                row.spawn((
                    Text::new("Damage Taken"),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgba(0.7, 0.7, 0.7, 1.0)),
                ));
                row.spawn((
                    Text::new(format!("{:.0}", stats.damage_taken)),
                    TextFont { font_size: 16.0, ..default() },
                    TextColor(Color::srgb(1.0, 0.4, 0.4)),
                ));
            });
            
            // =============== 按钮区 ===============
            // 再来一局按钮（主要按钮）
            card.spawn((
                Node {
                    width: Val::Px(260.0),
                    height: Val::Px(52.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    margin: UiRect::bottom(Val::Px(12.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.85, 0.55, 0.15)),
                BorderRadius::all(Val::Px(26.0)),
                RestartButton,
                Button,
            )).with_children(|btn| {
                btn.spawn((
                    Text::new("PLAY AGAIN"),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
            
            // 返回大厅按钮（次要按钮）
            card.spawn((
                Node {
                    width: Val::Px(260.0),
                    height: Val::Px(44.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                BorderColor(Color::srgba(0.5, 0.5, 0.5, 0.5)),
                BorderRadius::all(Val::Px(22.0)),
                StartButton, // 复用StartButton作为返回主菜单
                Button,
            )).with_children(|btn| {
                btn.spawn((
                    Text::new("BACK TO LOBBY"),
                    TextFont {
                        font_size: 16.0,
                        ..default()
                    },
                    TextColor(Color::srgba(0.7, 0.7, 0.7, 1.0)),
                ));
            });
            
            // 快捷键提示
            card.spawn((
                Node {
                    margin: UiRect::top(Val::Px(20.0)),
                    ..default()
                },
                Text::new("SPACE/ENTER - Play Again  |  ESC - Back to Lobby"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgba(0.4, 0.4, 0.4, 1.0)),
            ));
        });
    });
}

fn game_over_system(
    time: Res<Time>,
    mut next_state: ResMut<NextState<GameState>>,
    mut animated_query: Query<(&mut AnimatedText, &mut Transform)>,
    mut restart_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<RestartButton>)
    >,
    mut menu_query: Query<
        (&Interaction, &mut BackgroundColor, &mut BorderColor),
        (Changed<Interaction>, With<StartButton>, Without<RestartButton>)
    >,
    keyboard: Res<ButtonInput<KeyCode>>,
) {
    // 动画效果
    for (mut anim, mut _transform) in animated_query.iter_mut() {
        anim.timer += time.delta_secs();
        // 可以添加缩放动画等
    }
    
    // 重新开始按钮（橙色主按钮）
    for (interaction, mut bg_color) in restart_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                next_state.set(GameState::Playing);
            }
            Interaction::Hovered => {
                *bg_color = BackgroundColor(Color::srgb(0.95, 0.65, 0.2));
            }
            Interaction::None => {
                *bg_color = BackgroundColor(Color::srgb(0.85, 0.55, 0.15));
            }
        }
    }
    
    // 返回主菜单按钮（透明边框按钮）
    for (interaction, mut bg_color, mut border_color) in menu_query.iter_mut() {
        match *interaction {
            Interaction::Pressed => {
                next_state.set(GameState::MainMenu);
            }
            Interaction::Hovered => {
                *bg_color = BackgroundColor(Color::srgba(0.3, 0.3, 0.3, 0.3));
                *border_color = BorderColor(Color::srgba(0.7, 0.7, 0.7, 0.7));
            }
            Interaction::None => {
                *bg_color = BackgroundColor(Color::NONE);
                *border_color = BorderColor(Color::srgba(0.5, 0.5, 0.5, 0.5));
            }
        }
    }
    
    // 快捷键
    if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::MainMenu);
    }
}

fn cleanup_game_over(
    mut commands: Commands,
    query: Query<Entity, With<GameOverUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn_recursive();
    }
}

fn cleanup_game(
    mut commands: Commands,
    game_entities: Query<Entity, With<GameEntity>>,
) {
    // 只清理游戏实体
    for entity in game_entities.iter() {
        commands.entity(entity).despawn_recursive();
    }
}
