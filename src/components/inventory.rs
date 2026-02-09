//! # 网格化背包系统
//! 
//! 仿《暗区突围》/《逃离塔科夫》的网格背包系统
//! 
//! ## 设计理念
//! 
//! - 物品占据实际的2D网格空间
//! - 支持物品旋转（90度）
//! - 支持多个容器（背包、战术背心、口袋等）
//! - 高效的空间检测算法
//!
//! ## 性能优化
//! 
//! - 使用位图（Bitmap）存储占用状态，O(1) 查询
//! - 物品引用使用 Entity，支持ECS查询
//! - 容器预分配，减少动态内存分配

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ============================================================================
// 物品尺寸与位置
// ============================================================================

/// 网格坐标
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GridPos {
    pub x: u8,
    pub y: u8,
}

impl GridPos {
    pub fn new(x: u8, y: u8) -> Self {
        Self { x, y }
    }
}

/// 物品尺寸（宽x高）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemSize {
    pub width: u8,
    pub height: u8,
}

impl ItemSize {
    pub fn new(width: u8, height: u8) -> Self {
        Self { width, height }
    }
    
    /// 旋转后的尺寸
    pub fn rotated(&self) -> Self {
        Self {
            width: self.height,
            height: self.width,
        }
    }
    
    /// 占据的格子数
    pub fn cells(&self) -> u16 {
        self.width as u16 * self.height as u16
    }
}

// ============================================================================
// 物品数据
// ============================================================================

/// 物品类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemType {
    // 武器类
    PrimaryWeapon,      // 主武器（步枪、狙击枪等）
    SecondaryWeapon,    // 副武器（手枪）
    MeleeWeapon,        // 近战武器
    
    // 弹药类
    Ammunition,
    
    // 武器配件
    Optic,              // 瞄准镜
    Muzzle,             // 枪口配件
    Grip,               // 握把
    Stock,              // 枪托
    Magazine,           // 弹匣
    Handguard,          // 护木
    TacticalDevice,     // 战术配件
    
    // 装备类
    Helmet,             // 头盔
    BodyArmor,          // 护甲
    TacticalRig,        // 战术背心
    Backpack,           // 背包
    
    // 医疗物品
    Medkit,             // 医疗包
    Painkiller,         // 止痛药
    Bandage,            // 绷带
    Splint,             // 夹板
    Surgical,           // 手术包
    
    // 消耗品
    Food,               // 食物
    Water,              // 水
    
    // 战术物品
    Grenade,            // 手雷
    Flashbang,          // 闪光弹
    Smoke,              // 烟雾弹
    
    // 其他
    Key,                // 钥匙
    Container,          // 容器
    Valuable,           // 贵重物品
    Quest,              // 任务物品
}

/// 物品基础数据组件
/// 
/// 每个物品实体必须拥有此组件
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct ItemData {
    /// 物品唯一标识符
    pub id: String,
    /// 显示名称
    pub name: String,
    /// 物品类型
    pub item_type: ItemType,
    /// 基础尺寸（未旋转）
    pub base_size: ItemSize,
    /// 单个物品重量（kg）
    pub weight: f32,
    /// 是否可堆叠
    pub stackable: bool,
    /// 最大堆叠数量
    pub max_stack: u16,
    /// 当前堆叠数量
    pub current_stack: u16,
    /// 物品描述
    pub description: String,
}

impl ItemData {
    /// 创建一把狙击枪（2x6格）
    pub fn sniper_rifle(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            item_type: ItemType::PrimaryWeapon,
            base_size: ItemSize::new(2, 6), // 2格宽，6格高（躺放时6x2）
            weight: 4.5,
            stackable: false,
            max_stack: 1,
            current_stack: 1,
            description: "高精度狙击步枪".to_string(),
        }
    }
    
    /// 创建步枪（2x5格）
    pub fn assault_rifle(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            item_type: ItemType::PrimaryWeapon,
            base_size: ItemSize::new(2, 5),
            weight: 3.5,
            stackable: false,
            max_stack: 1,
            current_stack: 1,
            description: "突击步枪".to_string(),
        }
    }
    
    /// 创建弹药
    pub fn ammo(id: &str, name: &str, stack: u16) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            item_type: ItemType::Ammunition,
            base_size: ItemSize::new(1, 1),
            weight: 0.01 * stack as f32,
            stackable: true,
            max_stack: 60,
            current_stack: stack,
            description: "弹药".to_string(),
        }
    }
    
    /// 创建医疗包
    pub fn medkit(id: &str, name: &str) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            item_type: ItemType::Medkit,
            base_size: ItemSize::new(2, 2),
            weight: 0.5,
            stackable: false,
            max_stack: 1,
            current_stack: 1,
            description: "战术医疗包，可治疗所有部位".to_string(),
        }
    }
    
    /// 获取物品总重量
    pub fn total_weight(&self) -> f32 {
        self.weight * self.current_stack as f32
    }
}

// ============================================================================
// 背包内物品存储信息
// ============================================================================

/// 物品在容器中的存储信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredItem {
    /// 物品实体引用
    pub entity: Entity,
    /// 在容器中的位置（左上角）
    pub position: GridPos,
    /// 是否已旋转（90度）
    pub rotated: bool,
}

impl StoredItem {
    /// 获取实际占用尺寸
    pub fn actual_size(&self, base_size: ItemSize) -> ItemSize {
        if self.rotated {
            base_size.rotated()
        } else {
            base_size
        }
    }
    
    /// 获取占用的所有格子坐标
    pub fn occupied_cells(&self, base_size: ItemSize) -> Vec<GridPos> {
        let size = self.actual_size(base_size);
        let mut cells = Vec::with_capacity(size.cells() as usize);
        
        for dy in 0..size.height {
            for dx in 0..size.width {
                cells.push(GridPos::new(
                    self.position.x + dx,
                    self.position.y + dy,
                ));
            }
        }
        
        cells
    }
}

// ============================================================================
// 网格容器
// ============================================================================

/// 网格背包容器
/// 
/// 使用位图存储占用状态，支持高效的空间查询
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridContainer {
    /// 容器尺寸
    pub size: ItemSize,
    /// 占用位图（每bit代表一个格子）
    /// 最大支持 16x16 = 256 格
    occupancy_bitmap: u64,
    /// 扩展占用位图（用于更大的容器）
    occupancy_bitmap_ext: u64,
    /// 存储的物品列表
    items: Vec<StoredItem>,
}

impl GridContainer {
    /// 创建新容器
    pub fn new(width: u8, height: u8) -> Self {
        assert!(width <= 16 && height <= 16, "容器最大支持16x16");
        Self {
            size: ItemSize::new(width, height),
            occupancy_bitmap: 0,
            occupancy_bitmap_ext: 0,
            items: Vec::new(),
        }
    }
    
    /// 创建一个标准背包（10x8）
    pub fn backpack() -> Self {
        Self::new(10, 8)
    }
    
    /// 创建战术背心（4x5）
    pub fn tactical_rig() -> Self {
        Self::new(4, 5)
    }
    
    /// 创建口袋（2x2）
    pub fn pocket() -> Self {
        Self::new(2, 2)
    }
    
    /// 将格子坐标转换为位图索引
    fn pos_to_bit_index(&self, pos: GridPos) -> Option<usize> {
        if pos.x >= self.size.width || pos.y >= self.size.height {
            return None;
        }
        Some(pos.y as usize * self.size.width as usize + pos.x as usize)
    }
    
    /// 检查格子是否被占用
    pub fn is_occupied(&self, pos: GridPos) -> bool {
        if let Some(index) = self.pos_to_bit_index(pos) {
            if index < 64 {
                (self.occupancy_bitmap >> index) & 1 == 1
            } else if index < 128 {
                (self.occupancy_bitmap_ext >> (index - 64)) & 1 == 1
            } else {
                true // 超出范围视为占用
            }
        } else {
            true // 无效坐标视为占用
        }
    }
    
    /// 设置格子占用状态
    fn set_occupied(&mut self, pos: GridPos, occupied: bool) {
        if let Some(index) = self.pos_to_bit_index(pos) {
            if index < 64 {
                if occupied {
                    self.occupancy_bitmap |= 1 << index;
                } else {
                    self.occupancy_bitmap &= !(1 << index);
                }
            } else if index < 128 {
                let idx = index - 64;
                if occupied {
                    self.occupancy_bitmap_ext |= 1 << idx;
                } else {
                    self.occupancy_bitmap_ext &= !(1 << idx);
                }
            }
        }
    }
    
    /// 检查物品是否可以放置在指定位置
    pub fn can_place(&self, pos: GridPos, size: ItemSize, rotated: bool) -> bool {
        let actual_size = if rotated { size.rotated() } else { size };
        
        // 检查是否超出边界
        if pos.x + actual_size.width > self.size.width ||
           pos.y + actual_size.height > self.size.height {
            return false;
        }
        
        // 检查所有格子是否空闲
        for dy in 0..actual_size.height {
            for dx in 0..actual_size.width {
                let check_pos = GridPos::new(pos.x + dx, pos.y + dy);
                if self.is_occupied(check_pos) {
                    return false;
                }
            }
        }
        
        true
    }
    
    /// 尝试自动找到可放置的位置
    /// 
    /// 返回 (位置, 是否旋转)
    pub fn find_space(&self, size: ItemSize) -> Option<(GridPos, bool)> {
        // 先尝试不旋转
        for y in 0..self.size.height {
            for x in 0..self.size.width {
                let pos = GridPos::new(x, y);
                if self.can_place(pos, size, false) {
                    return Some((pos, false));
                }
            }
        }
        
        // 再尝试旋转
        if size.width != size.height {
            for y in 0..self.size.height {
                for x in 0..self.size.width {
                    let pos = GridPos::new(x, y);
                    if self.can_place(pos, size, true) {
                        return Some((pos, true));
                    }
                }
            }
        }
        
        None
    }
    
    /// 放置物品
    /// 
    /// 返回是否成功
    pub fn place_item(&mut self, entity: Entity, pos: GridPos, size: ItemSize, rotated: bool) -> bool {
        if !self.can_place(pos, size, rotated) {
            return false;
        }
        
        let stored = StoredItem {
            entity,
            position: pos,
            rotated,
        };
        
        // 标记占用
        for cell in stored.occupied_cells(size) {
            self.set_occupied(cell, true);
        }
        
        self.items.push(stored);
        true
    }
    
    /// 自动放置物品
    pub fn auto_place(&mut self, entity: Entity, size: ItemSize) -> bool {
        if let Some((pos, rotated)) = self.find_space(size) {
            self.place_item(entity, pos, size, rotated)
        } else {
            false
        }
    }
    
    /// 移除物品
    pub fn remove_item(&mut self, entity: Entity, size: ItemSize) -> bool {
        if let Some(index) = self.items.iter().position(|item| item.entity == entity) {
            let stored = self.items.remove(index);
            
            // 清除占用
            for cell in stored.occupied_cells(size) {
                self.set_occupied(cell, false);
            }
            
            true
        } else {
            false
        }
    }
    
    /// 获取指定位置的物品
    pub fn get_item_at(&self, pos: GridPos) -> Option<Entity> {
        // 注意：这需要配合物品尺寸查询才能准确
        // 简化实现：遍历所有物品
        for stored in &self.items {
            if stored.position.x == pos.x && stored.position.y == pos.y {
                return Some(stored.entity);
            }
        }
        None
    }
    
    /// 获取所有物品
    pub fn get_items(&self) -> &[StoredItem] {
        &self.items
    }
    
    /// 获取剩余空间（格子数）
    pub fn free_space(&self) -> u16 {
        let total = self.size.cells();
        let occupied = self.occupancy_bitmap.count_ones() as u16 
            + self.occupancy_bitmap_ext.count_ones() as u16;
        total - occupied
    }
    
    /// 获取容量使用百分比
    pub fn usage_percent(&self) -> f32 {
        let total = self.size.cells() as f32;
        let free = self.free_space() as f32;
        (total - free) / total
    }
}

// ============================================================================
// 完整背包系统组件
// ============================================================================

/// 容器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContainerType {
    /// 主背包
    Backpack,
    /// 战术背心
    TacticalRig,
    /// 左口袋
    PocketLeft,
    /// 右口袋
    PocketRight,
    /// 安全容器（死亡不掉落）
    SecureContainer,
}

/// 完整的背包系统组件
/// 
/// 管理角色的所有容器
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct InventorySystem {
    /// 各容器
    containers: HashMap<ContainerType, GridContainer>,
    /// 当前负重（kg）
    pub current_weight: f32,
    /// 最大负重（kg）
    pub max_weight: f32,
}

impl Default for InventorySystem {
    fn default() -> Self {
        Self::new()
    }
}

impl InventorySystem {
    pub fn new() -> Self {
        let mut containers = HashMap::new();
        containers.insert(ContainerType::PocketLeft, GridContainer::pocket());
        containers.insert(ContainerType::PocketRight, GridContainer::pocket());
        
        Self {
            containers,
            current_weight: 0.0,
            max_weight: 40.0, // 40kg 基础负重
        }
    }
    
    /// 装备背包
    pub fn equip_backpack(&mut self, size: ItemSize) {
        self.containers.insert(
            ContainerType::Backpack,
            GridContainer::new(size.width, size.height)
        );
    }
    
    /// 装备战术背心
    pub fn equip_rig(&mut self, size: ItemSize) {
        self.containers.insert(
            ContainerType::TacticalRig,
            GridContainer::new(size.width, size.height)
        );
    }
    
    /// 装备安全容器
    pub fn equip_secure_container(&mut self, size: ItemSize) {
        self.containers.insert(
            ContainerType::SecureContainer,
            GridContainer::new(size.width, size.height)
        );
    }
    
    /// 获取容器
    pub fn get_container(&self, container_type: ContainerType) -> Option<&GridContainer> {
        self.containers.get(&container_type)
    }
    
    /// 获取可变容器
    pub fn get_container_mut(&mut self, container_type: ContainerType) -> Option<&mut GridContainer> {
        self.containers.get_mut(&container_type)
    }
    
    /// 尝试在任意容器中放置物品
    /// 
    /// 返回放置成功的容器类型
    pub fn auto_place_item(&mut self, entity: Entity, size: ItemSize, weight: f32) -> Option<ContainerType> {
        // 检查重量
        if self.current_weight + weight > self.max_weight {
            return None;
        }
        
        // 优先级：口袋 -> 战术背心 -> 背包
        let priority = [
            ContainerType::PocketLeft,
            ContainerType::PocketRight,
            ContainerType::TacticalRig,
            ContainerType::Backpack,
        ];
        
        for container_type in priority {
            if let Some(container) = self.containers.get_mut(&container_type) {
                if container.auto_place(entity, size) {
                    self.current_weight += weight;
                    return Some(container_type);
                }
            }
        }
        
        None
    }
    
    /// 从指定容器移除物品
    pub fn remove_item(&mut self, container_type: ContainerType, entity: Entity, size: ItemSize, weight: f32) -> bool {
        if let Some(container) = self.containers.get_mut(&container_type) {
            if container.remove_item(entity, size) {
                self.current_weight = (self.current_weight - weight).max(0.0);
                return true;
            }
        }
        false
    }
    
    /// 计算总剩余空间
    pub fn total_free_space(&self) -> u16 {
        self.containers.values().map(|c| c.free_space()).sum()
    }
    
    /// 检查是否超重
    pub fn is_overweight(&self) -> bool {
        self.current_weight > self.max_weight
    }
    
    /// 获取所有容器中的物品
    pub fn all_items(&self) -> Vec<(ContainerType, Entity)> {
        let mut result = Vec::new();
        for (container_type, container) in &self.containers {
            for stored in container.get_items() {
                result.push((*container_type, stored.entity));
            }
        }
        result
    }
}

// ============================================================================
// 快捷栏系统
// ============================================================================

/// 快捷栏槽位
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuickSlot {
    Primary,    // 主武器
    Secondary,  // 副武器
    Melee,      // 近战武器
    Grenade,    // 手雷
    Heal1,      // 医疗物品1
    Heal2,      // 医疗物品2
}

/// 快捷栏组件
#[derive(Component, Debug, Clone, Default)]
pub struct QuickBar {
    slots: HashMap<QuickSlot, Option<Entity>>,
}

impl QuickBar {
    pub fn new() -> Self {
        let mut slots = HashMap::new();
        slots.insert(QuickSlot::Primary, None);
        slots.insert(QuickSlot::Secondary, None);
        slots.insert(QuickSlot::Melee, None);
        slots.insert(QuickSlot::Grenade, None);
        slots.insert(QuickSlot::Heal1, None);
        slots.insert(QuickSlot::Heal2, None);
        Self { slots }
    }
    
    pub fn set_slot(&mut self, slot: QuickSlot, item: Option<Entity>) {
        self.slots.insert(slot, item);
    }
    
    pub fn get_slot(&self, slot: QuickSlot) -> Option<Entity> {
        self.slots.get(&slot).copied().flatten()
    }
}

// ============================================================================
// 测试
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_grid_container_creation() {
        let container = GridContainer::backpack();
        assert_eq!(container.size.width, 10);
        assert_eq!(container.size.height, 8);
        assert_eq!(container.free_space(), 80);
    }
    
    #[test]
    fn test_item_placement() {
        let mut container = GridContainer::new(10, 10);
        let entity = Entity::from_raw(1);
        let size = ItemSize::new(2, 3);
        
        assert!(container.can_place(GridPos::new(0, 0), size, false));
        assert!(container.place_item(entity, GridPos::new(0, 0), size, false));
        
        // 同一位置无法再放置
        assert!(!container.can_place(GridPos::new(0, 0), size, false));
        assert!(!container.can_place(GridPos::new(1, 1), size, false));
        
        // 旁边可以放置
        assert!(container.can_place(GridPos::new(2, 0), size, false));
    }
    
    #[test]
    fn test_sniper_rifle_rotation() {
        let mut container = GridContainer::new(8, 4); // 宽容器
        let entity = Entity::from_raw(1);
        let size = ItemSize::new(2, 6); // 狙击枪 2x6
        
        // 不旋转放不下（高度不够）
        assert!(!container.can_place(GridPos::new(0, 0), size, false));
        
        // 旋转后可以放下（变成6x2）
        assert!(container.can_place(GridPos::new(0, 0), size, true));
        assert!(container.place_item(entity, GridPos::new(0, 0), size, true));
    }
    
    #[test]
    fn test_auto_place() {
        let mut container = GridContainer::new(4, 4);
        
        for i in 0..4 {
            let entity = Entity::from_raw(i);
            let size = ItemSize::new(2, 2);
            assert!(container.auto_place(entity, size));
        }
        
        // 第5个放不下
        let entity = Entity::from_raw(5);
        assert!(!container.auto_place(entity, ItemSize::new(2, 2)));
    }
    
    #[test]
    fn test_inventory_weight() {
        let mut inventory = InventorySystem::new();
        inventory.equip_backpack(ItemSize::new(10, 8));
        
        let entity = Entity::from_raw(1);
        
        // 放置一个重物品
        assert!(inventory.auto_place_item(entity, ItemSize::new(2, 2), 10.0).is_some());
        assert_eq!(inventory.current_weight, 10.0);
        
        // 尝试放置超重物品
        let entity2 = Entity::from_raw(2);
        assert!(inventory.auto_place_item(entity2, ItemSize::new(1, 1), 50.0).is_none());
    }
}
