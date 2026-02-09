//! # 世界生成系统
//! 
//! 程序化地形生成、植被分布、建筑放置
//! 
//! ## 高度图地形生成
//! 
//! ```text
//! 灰度图读取 → 顶点生成 → 法线计算 → 网格创建 → 碰撞体生成
//! ```
//! 
//! ## GPU Instancing 树木生成
//! 
//! ```text
//! 噪声图采样 → 有效位置筛选 → 实例数据生成 → GPU 批量渲染
//! ```

use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy_rapier3d::prelude::*;
use noise::{NoiseFn, Perlin};
use rand::prelude::*;
use crate::components::world::*;
use crate::components::physics::Penetrable;

// ============================================================================
// 高度图地形生成
// ============================================================================

/// 地形配置
#[derive(Resource, Debug, Clone)]
pub struct TerrainConfig {
    /// 地形尺寸（米）
    pub size: f32,
    /// 高度图分辨率
    pub resolution: u32,
    /// 最大高度
    pub max_height: f32,
    /// 纹理平铺次数
    pub texture_tiling: f32,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            size: 500.0,
            resolution: 128,
            max_height: 50.0,
            texture_tiling: 50.0,
        }
    }
}

/// 从灰度图生成地形网格
/// 
/// # 参数
/// - `heightmap`: 高度数据（0.0 - 1.0）
/// - `width`, `height`: 高度图尺寸
/// - `terrain_size`: 地形实际尺寸（米）
/// - `max_height`: 最大高度（米）
pub fn generate_terrain_mesh(
    heightmap: &[f32],
    width: u32,
    height: u32,
    terrain_size: f32,
    max_height: f32,
) -> Mesh {
    let vertex_count = (width * height) as usize;
    let mut positions = Vec::with_capacity(vertex_count);
    let mut normals = Vec::with_capacity(vertex_count);
    let mut uvs = Vec::with_capacity(vertex_count);
    
    let scale_x = terrain_size / (width - 1) as f32;
    let scale_z = terrain_size / (height - 1) as f32;
    
    // 生成顶点位置和UV
    for z in 0..height {
        for x in 0..width {
            let idx = (z * width + x) as usize;
            let h = heightmap[idx] * max_height;
            
            let pos_x = x as f32 * scale_x - terrain_size / 2.0;
            let pos_z = z as f32 * scale_z - terrain_size / 2.0;
            
            positions.push([pos_x, h, pos_z]);
            uvs.push([x as f32 / width as f32, z as f32 / height as f32]);
        }
    }
    
    // 计算法线
    for z in 0..height {
        for x in 0..width {
            let idx = (z * width + x) as usize;
            
            // 使用相邻顶点计算法线
            let left = if x > 0 { positions[(z * width + x - 1) as usize][1] } else { positions[idx][1] };
            let right = if x < width - 1 { positions[(z * width + x + 1) as usize][1] } else { positions[idx][1] };
            let up = if z > 0 { positions[((z - 1) * width + x) as usize][1] } else { positions[idx][1] };
            let down = if z < height - 1 { positions[((z + 1) * width + x) as usize][1] } else { positions[idx][1] };
            
            let normal = Vec3::new(
                left - right,
                2.0 * scale_x,
                up - down,
            ).normalize();
            
            normals.push([normal.x, normal.y, normal.z]);
        }
    }
    
    // 生成索引
    let mut indices = Vec::new();
    for z in 0..height - 1 {
        for x in 0..width - 1 {
            let top_left = z * width + x;
            let top_right = top_left + 1;
            let bottom_left = (z + 1) * width + x;
            let bottom_right = bottom_left + 1;
            
            // 第一个三角形
            indices.push(top_left);
            indices.push(bottom_left);
            indices.push(top_right);
            
            // 第二个三角形
            indices.push(top_right);
            indices.push(bottom_left);
            indices.push(bottom_right);
        }
    }
    
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    
    mesh
}

/// 使用 Perlin 噪声生成高度图
pub fn generate_perlin_heightmap(width: u32, height: u32, seed: u32) -> Vec<f32> {
    let perlin = Perlin::new(seed);
    let mut heightmap = vec![0.0; (width * height) as usize];
    
    // 多层噪声叠加（分形布朗运动）
    let octaves = 6;
    let mut amplitude = 1.0;
    let mut frequency = 0.005;
    let mut max_value = 0.0;
    
    for octave in 0..octaves {
        for z in 0..height {
            for x in 0..width {
                let idx = (z * width + x) as usize;
                let noise_value = perlin.get([
                    x as f64 * frequency,
                    z as f64 * frequency,
                ]) as f32;
                
                heightmap[idx] += (noise_value + 1.0) * 0.5 * amplitude;
            }
        }
        
        max_value += amplitude;
        amplitude *= 0.5;
        frequency *= 2.0;
    }
    
    // 归一化
    for h in heightmap.iter_mut() {
        *h /= max_value;
    }
    
    heightmap
}

/// 生成地形碰撞体
pub fn generate_terrain_collider(
    heightmap: &[f32],
    width: u32,
    height: u32,
    terrain_size: f32,
    max_height: f32,
) -> Collider {
    let _scale_x = terrain_size / (width - 1) as f32;
    let _scale_z = terrain_size / (height - 1) as f32;
    
    // 转换为 Rapier 需要的格式（一维数组）
    let heights: Vec<f32> = (0..height)
        .flat_map(|z| {
            (0..width)
                .map(move |x| heightmap[(z * width + x) as usize] * max_height)
        })
        .collect();
    
    // 创建高度场碰撞体
    Collider::heightfield(
        heights,
        height as usize,
        width as usize,
        Vec3::new(terrain_size, 1.0, terrain_size),
    )
}

/// 生成地形系统
pub fn spawn_terrain(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<TerrainConfig>,
) {
    info!("Generating terrain...");
    
    // 生成高度图
    let heightmap = generate_perlin_heightmap(
        config.resolution,
        config.resolution,
        12345,
    );
    
    // 生成网格
    let mesh = generate_terrain_mesh(
        &heightmap,
        config.resolution,
        config.resolution,
        config.size,
        config.max_height,
    );
    
    // 生成碰撞体
    let collider = generate_terrain_collider(
        &heightmap,
        config.resolution,
        config.resolution,
        config.size,
        config.max_height,
    );
    
    // 创建材质
    let material = StandardMaterial {
        base_color: Color::srgb(0.3, 0.5, 0.2),
        perceptual_roughness: 0.9,
        ..default()
    };
    
    // 生成实体
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(material)),
        Transform::default(),
        collider,
        RigidBody::Fixed,
        TerrainChunk {
            chunk_coord: IVec2::ZERO,
            size: config.size,
            resolution: config.resolution,
        },
    ));
    
    info!("Terrain generated: {}x{} meters", config.size, config.size);
}

// ============================================================================
// GPU Instancing 树木生成
// ============================================================================

/// 树木配置
#[derive(Resource, Debug, Clone)]
pub struct VegetationConfig {
    /// 树木数量
    pub tree_count: u32,
    /// 最小间距
    pub min_spacing: f32,
    /// 放置区域大小
    pub area_size: f32,
    /// 密度噪声频率
    pub density_frequency: f64,
    /// 最小坡度（超过此坡度不放置）
    pub max_slope: f32,
}

impl Default for VegetationConfig {
    fn default() -> Self {
        Self {
            tree_count: 5000,
            min_spacing: 3.0,
            area_size: 500.0,
            density_frequency: 0.02,
            max_slope: 30.0,
        }
    }
}

/// 树木实例数据
#[derive(Debug, Clone)]
pub struct TreeInstance {
    pub position: Vec3,
    pub rotation: f32,
    pub scale: f32,
    pub tree_type: u8,
}

/// 使用噪声图生成树木位置
pub fn generate_tree_positions(
    config: &VegetationConfig,
    terrain_heightmap: &[f32],
    terrain_width: u32,
    terrain_height: u32,
    terrain_size: f32,
    max_terrain_height: f32,
    seed: u32,
) -> Vec<TreeInstance> {
    let mut rng = StdRng::seed_from_u64(seed as u64);
    let density_noise = Perlin::new(seed + 1);
    
    let mut instances = Vec::with_capacity(config.tree_count as usize);
    let mut attempts = 0;
    let max_attempts = config.tree_count * 10;
    
    while instances.len() < config.tree_count as usize && attempts < max_attempts {
        attempts += 1;
        
        // 随机位置
        let x = rng.gen_range(-config.area_size / 2.0..config.area_size / 2.0);
        let z = rng.gen_range(-config.area_size / 2.0..config.area_size / 2.0);
        
        // 检查密度噪声
        let density = (density_noise.get([
            x as f64 * config.density_frequency,
            z as f64 * config.density_frequency,
        ]) + 1.0) * 0.5;
        
        if rng.gen::<f64>() > density {
            continue;
        }
        
        // 采样地形高度
        let terrain_x = ((x + terrain_size / 2.0) / terrain_size * (terrain_width - 1) as f32) as u32;
        let terrain_z = ((z + terrain_size / 2.0) / terrain_size * (terrain_height - 1) as f32) as u32;
        
        if terrain_x >= terrain_width || terrain_z >= terrain_height {
            continue;
        }
        
        let height_idx = (terrain_z * terrain_width + terrain_x) as usize;
        let y = terrain_heightmap[height_idx] * max_terrain_height;
        
        // 检查坡度（简化：使用相邻高度差）
        let slope = calculate_slope(
            terrain_heightmap,
            terrain_width,
            terrain_height,
            terrain_x,
            terrain_z,
            max_terrain_height,
        );
        
        if slope > config.max_slope.to_radians() {
            continue;
        }
        
        // 检查最小间距
        let position = Vec3::new(x, y, z);
        let too_close = instances.iter().any(|other: &TreeInstance| {
            other.position.distance(position) < config.min_spacing
        });
        
        if too_close {
            continue;
        }
        
        // 添加树木实例
        instances.push(TreeInstance {
            position,
            rotation: rng.gen_range(0.0..std::f32::consts::TAU),
            scale: rng.gen_range(0.8..1.5),
            tree_type: rng.gen_range(0..3),
        });
    }
    
    info!("Generated {} trees out of {} requested", instances.len(), config.tree_count);
    instances
}

/// 计算地形坡度
fn calculate_slope(
    heightmap: &[f32],
    width: u32,
    height: u32,
    x: u32,
    z: u32,
    max_height: f32,
) -> f32 {
    let idx = (z * width + x) as usize;
    let h = heightmap[idx] * max_height;
    
    let left = if x > 0 { heightmap[(z * width + x - 1) as usize] * max_height } else { h };
    let right = if x < width - 1 { heightmap[(z * width + x + 1) as usize] * max_height } else { h };
    let up = if z > 0 { heightmap[((z - 1) * width + x) as usize] * max_height } else { h };
    let down = if z < height - 1 { heightmap[((z + 1) * width + x) as usize] * max_height } else { h };
    
    let dx = (right - left).abs();
    let dz = (down - up).abs();
    
    (dx * dx + dz * dz).sqrt().atan()
}

/// 生成树木实体（使用 GPU Instancing）
/// 
/// # 注意
/// Bevy 的 GPU Instancing 通过 InstanceMaterialData 实现
/// 这里使用简化方案：生成多个实体，Bevy 会自动批处理
pub fn spawn_trees(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    vegetation_config: Res<VegetationConfig>,
    terrain_config: Res<TerrainConfig>,
) {
    info!("Generating vegetation...");
    
    // 生成高度图用于树木放置
    let heightmap = generate_perlin_heightmap(
        terrain_config.resolution,
        terrain_config.resolution,
        12345,
    );
    
    // 生成树木位置
    let tree_instances = generate_tree_positions(
        &vegetation_config,
        &heightmap,
        terrain_config.resolution,
        terrain_config.resolution,
        terrain_config.size,
        terrain_config.max_height,
        54321,
    );
    
    // 创建树木网格（简化的圆锥 + 圆柱）
    let trunk_mesh = meshes.add(Cylinder::new(0.15, 3.0));
    let foliage_mesh = meshes.add(Cone { radius: 1.5, height: 4.0 });
    
    let trunk_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 0.25, 0.1),
        perceptual_roughness: 0.9,
        ..default()
    });
    
    let foliage_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.4, 0.15),
        perceptual_roughness: 0.8,
        ..default()
    });
    
    // 生成树木实体
    for instance in tree_instances {
        let tree_transform = Transform::from_translation(instance.position)
            .with_rotation(Quat::from_rotation_y(instance.rotation))
            .with_scale(Vec3::splat(instance.scale));
        
        // 树干
        commands.spawn((
            Mesh3d(trunk_mesh.clone()),
            MeshMaterial3d(trunk_material.clone()),
            Transform::from_translation(instance.position + Vec3::Y * 1.5)
                .with_scale(Vec3::splat(instance.scale)),
            // 树干可以被子弹穿透
            Penetrable::wood(0.3),
            Collider::cylinder(1.5 * instance.scale, 0.15 * instance.scale),
            RigidBody::Fixed,
        ));
        
        // 树冠
        commands.spawn((
            Mesh3d(foliage_mesh.clone()),
            MeshMaterial3d(foliage_material.clone()),
            Transform::from_translation(instance.position + Vec3::Y * 5.0)
                .with_scale(Vec3::splat(instance.scale)),
        ));
    }
    
    info!("Vegetation spawned");
}

// ============================================================================
// 建筑生成
// ============================================================================

/// 建筑生成配置
#[derive(Resource, Debug, Clone)]
pub struct BuildingConfig {
    pub building_count: u32,
    pub min_spacing: f32,
    pub area_size: f32,
}

impl Default for BuildingConfig {
    fn default() -> Self {
        Self {
            building_count: 20,
            min_spacing: 30.0,
            area_size: 400.0,
        }
    }
}

/// 生成简单的建筑
pub fn spawn_buildings(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    config: Res<BuildingConfig>,
    terrain_config: Res<TerrainConfig>,
) {
    info!("Generating buildings...");
    
    let mut rng = StdRng::seed_from_u64(98765);
    let heightmap = generate_perlin_heightmap(
        terrain_config.resolution,
        terrain_config.resolution,
        12345,
    );
    
    let mut buildings = Vec::new();
    
    for _ in 0..config.building_count {
        let x = rng.gen_range(-config.area_size / 2.0..config.area_size / 2.0);
        let z = rng.gen_range(-config.area_size / 2.0..config.area_size / 2.0);
        
        // 采样地形高度
        let terrain_x = ((x + terrain_config.size / 2.0) / terrain_config.size 
            * (terrain_config.resolution - 1) as f32) as u32;
        let terrain_z = ((z + terrain_config.size / 2.0) / terrain_config.size 
            * (terrain_config.resolution - 1) as f32) as u32;
        
        let terrain_x = terrain_x.min(terrain_config.resolution - 1);
        let terrain_z = terrain_z.min(terrain_config.resolution - 1);
        
        let height_idx = (terrain_z * terrain_config.resolution + terrain_x) as usize;
        let y = heightmap[height_idx] * terrain_config.max_height;
        
        let position = Vec3::new(x, y, z);
        
        // 检查间距
        let too_close = buildings.iter().any(|other: &Vec3| {
            other.distance(position) < config.min_spacing
        });
        
        if too_close {
            continue;
        }
        
        buildings.push(position);
        
        // 随机建筑尺寸
        let width = rng.gen_range(8.0..15.0);
        let depth = rng.gen_range(8.0..15.0);
        let height = rng.gen_range(4.0..10.0);
        
        // 建筑主体
        let building_mesh = meshes.add(Cuboid::new(width, height, depth));
        let building_material = materials.add(StandardMaterial {
            base_color: Color::srgb(
                rng.gen_range(0.4..0.7),
                rng.gen_range(0.4..0.6),
                rng.gen_range(0.4..0.5),
            ),
            perceptual_roughness: 0.8,
            ..default()
        });
        
        commands.spawn((
            Mesh3d(building_mesh),
            MeshMaterial3d(building_material),
            Transform::from_translation(position + Vec3::Y * height / 2.0),
            Collider::cuboid(width / 2.0, height / 2.0, depth / 2.0),
            RigidBody::Fixed,
            crate::components::physics::Penetrable::concrete(0.3),
            Building {
                building_type: BuildingType::Residential,
                entrances: vec![position + Vec3::new(0.0, 0.0, depth / 2.0)],
                explored: false,
                loot_points: rng.gen_range(2..6),
            },
        ));
    }
    
    info!("Generated {} buildings", buildings.len());
}

// ============================================================================
// 物资生成点
// ============================================================================

/// 生成物资刷新点
pub fn spawn_loot_points(
    mut commands: Commands,
    building_query: Query<(&Transform, &Building)>,
) {
    let mut rng = StdRng::seed_from_u64(11111);
    
    for (transform, building) in building_query.iter() {
        let building_pos = transform.translation;
        
        for i in 0..building.loot_points {
            // 在建筑周围生成物资点
            let offset = Vec3::new(
                rng.gen_range(-5.0..5.0),
                0.5,
                rng.gen_range(-5.0..5.0),
            );
            
            let position = building_pos + offset;
            
            let loot_table = match i % 4 {
                0 => LootTable::Weapon,
                1 => LootTable::Ammo,
                2 => LootTable::Medical,
                _ => LootTable::Common,
            };
            
            commands.spawn(LootSpawn {
                position,
                loot_table,
                looted: false,
                respawn_time: 0.0, // 不重生
                last_looted_time: 0.0,
            });
        }
    }
}

// ============================================================================
// 安全区系统
// ============================================================================

/// 初始化安全区
pub fn init_safe_zone(mut commands: Commands, terrain_config: Res<TerrainConfig>) {
    let initial_radius = terrain_config.size / 2.0 * 1.2; // 比地图略大
    
    commands.spawn(SafeZone::new(Vec2::ZERO, initial_radius));
    
    info!("Safe zone initialized with radius: {}", initial_radius);
}

/// 更新安全区（缩圈）
pub fn update_safe_zone(
    mut safe_zone_query: Query<&mut SafeZone>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    for mut zone in safe_zone_query.iter_mut() {
        zone.update(delta);
    }
}

/// 安全区伤害
pub fn apply_safe_zone_damage(
    safe_zone_query: Query<&SafeZone>,
    mut player_query: Query<(&Transform, &mut crate::components::health::BodyHealth), With<crate::components::player::Player>>,
    time: Res<Time>,
) {
    let delta = time.delta_secs();
    
    let Ok(zone) = safe_zone_query.get_single() else {
        return;
    };
    
    for (transform, mut health) in player_query.iter_mut() {
        let position = Vec2::new(transform.translation.x, transform.translation.z);
        let damage = zone.calculate_damage(position, delta);
        
        if damage > 0.0 {
            // 分散伤害到各部位
            for part in crate::components::health::BodyPart::ALL {
                health.get_mut(part).take_damage(damage / 7.0);
            }
        }
    }
}

// ============================================================================
// 世界系统插件
// ============================================================================

/// 世界系统插件
pub struct WorldSystemPlugin;

impl Plugin for WorldSystemPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainConfig>()
            .init_resource::<VegetationConfig>()
            .init_resource::<BuildingConfig>()
            .init_resource::<WeatherState>()
            .add_systems(Startup, (
                spawn_terrain,
                spawn_trees,
                spawn_buildings,
                init_safe_zone,
            ).chain())
            .add_systems(
                Update,
                (
                    spawn_loot_points.run_if(run_once),
                    update_safe_zone,
                    apply_safe_zone_damage,
                ).run_if(in_state(crate::GameState::Playing))
            );
    }
}

/// 只运行一次的条件
fn run_once(mut ran: Local<bool>) -> bool {
    if *ran {
        false
    } else {
        *ran = true;
        true
    }
}
