//! # AI 插件
//! 
//! 敌人 AI 系统

use bevy::prelude::*;
use bevy_rapier3d::prelude::*;
use crate::components::ai::*;
use crate::components::health::*;
use crate::components::weapon::*;
use crate::systems::ai::AISystemPlugin;
use crate::GameState;

/// AI 插件
pub struct AIPlugin;

impl Plugin for AIPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_plugins(AISystemPlugin)
            .add_systems(OnEnter(GameState::Playing), spawn_enemies);
    }
}

/// 生成敌人
fn spawn_enemies(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    info!("Spawning enemies...");
    
    let enemy_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.2, 0.2),
        ..default()
    });
    
    let enemy_mesh = meshes.add(Capsule3d::new(0.3, 1.6));
    
    // 生成多个敌人
    let spawn_positions = vec![
        Vec3::new(20.0, 5.0, 20.0),
        Vec3::new(-20.0, 5.0, 30.0),
        Vec3::new(30.0, 5.0, -20.0),
        Vec3::new(-30.0, 5.0, -30.0),
        Vec3::new(50.0, 5.0, 0.0),
        Vec3::new(0.0, 5.0, 50.0),
        Vec3::new(-50.0, 5.0, 50.0),
        Vec3::new(40.0, 5.0, 40.0),
    ];
    
    for (i, pos) in spawn_positions.iter().enumerate() {
        let difficulty = match i % 4 {
            0 => AIDifficulty::Easy,
            1 => AIDifficulty::Normal,
            2 => AIDifficulty::Hard,
            _ => AIDifficulty::Elite,
        };
        
        let patrol_points = generate_patrol_points(*pos, 20.0, 4);
        
        // 敌人实体
        let enemy_entity = commands.spawn((
            // 渲染
            Mesh3d(enemy_mesh.clone()),
            MeshMaterial3d(enemy_material.clone()),
            Transform::from_translation(*pos),
            
            // AI 组件
            AIAgentBundle {
                config: AIConfig::with_difficulty(difficulty),
                navigation: AINavigation {
                    patrol_points,
                    ..Default::default()
                },
                combat: AICombat {
                    burst_limit: match difficulty {
                        AIDifficulty::Easy => 3,
                        AIDifficulty::Normal => 5,
                        AIDifficulty::Hard => 8,
                        AIDifficulty::Elite | AIDifficulty::Boss => 12,
                    },
                    ..Default::default()
                },
                ..Default::default()
            },
            
            // 健康系统
            BodyHealth::new(),
            
            // 物理
            Collider::capsule_y(0.8, 0.3),
            RigidBody::KinematicPositionBased,
        )).id();
        
        // 给敌人装备武器
        let weapon = commands.spawn((
            WeaponBundle::akm(),
            Transform::default(),
        )).id();
        
        commands.entity(enemy_entity).add_child(weapon);
    }
    
    info!("Spawned {} enemies", spawn_positions.len());
}

/// 生成巡逻点
fn generate_patrol_points(center: Vec3, radius: f32, count: usize) -> Vec<Vec3> {
    let mut points = Vec::with_capacity(count);
    
    for i in 0..count {
        let angle = (i as f32 / count as f32) * std::f32::consts::TAU;
        let offset = Vec3::new(
            angle.cos() * radius,
            0.0,
            angle.sin() * radius,
        );
        points.push(center + offset);
    }
    
    points
}
