use std::sync::{Arc, Mutex};

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::engine::game::GameEngine;
use crate::engine::types::*;

const TILE_SIZE: f32 = 36.0;
const GRID_WIDTH: usize = 20;
const GRID_HEIGHT: usize = 15;
const HUD_HEIGHT: f32 = 30.0;

// ── Resources ──────────────────────────────────────────────────────

#[derive(Resource)]
pub struct GameEngineRes(pub Arc<Mutex<GameEngine>>);

#[derive(Resource)]
pub struct SnapshotRes(pub GameSnapshot);

#[derive(Resource)]
pub struct SelectedTower(pub TowerType);

impl Default for SelectedTower {
    fn default() -> Self {
        Self(TowerType::Gatling)
    }
}

#[derive(Resource)]
pub(crate) struct SharedAssets {
    enemy_mesh: Handle<Mesh>,
    projectile_mesh: Handle<Mesh>,
    dot_mesh: Handle<Mesh>,
    enemy_mat: Handle<ColorMaterial>,
    proj_yellow_mat: Handle<ColorMaterial>,
    proj_orange_mat: Handle<ColorMaterial>,
    dot_mat: Handle<ColorMaterial>,
}

// ── Components ─────────────────────────────────────────────────────

#[derive(Component)]
pub(crate) struct GridTile {
    gx: usize,
    gy: usize,
}

#[derive(Component)]
pub(crate) struct DynamicEntity;

#[derive(Component)]
pub(crate) struct HudText;

// ── Startup Systems ────────────────────────────────────────────────

pub fn setup_camera(mut commands: Commands) {
    // Offset camera +15 Y so the grid sits below the 30px HUD bar
    commands.spawn((Camera2d, Transform::from_xyz(0.0, 15.0, 0.0)));
}

pub fn setup_shared_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.insert_resource(SharedAssets {
        enemy_mesh: meshes.add(Circle::new(TILE_SIZE * 0.3)),
        projectile_mesh: meshes.add(Circle::new(3.0)),
        dot_mesh: meshes.add(Circle::new(2.5)),
        enemy_mat: materials.add(ColorMaterial::from_color(Color::srgb(0.9, 0.2, 0.2))),
        proj_yellow_mat: materials.add(ColorMaterial::from_color(Color::srgb(1.0, 1.0, 0.0))),
        proj_orange_mat: materials.add(ColorMaterial::from_color(Color::srgb(1.0, 0.6, 0.0))),
        dot_mat: materials.add(ColorMaterial::from_color(Color::WHITE)),
    });
}

pub fn spawn_grid_tiles(mut commands: Commands, snapshot: Res<SnapshotRes>) {
    for gy in 0..GRID_HEIGHT {
        for gx in 0..GRID_WIDTH {
            let color = tile_color(snapshot.0.grid[gy][gx]);
            let (wx, wy) = grid_to_world(
                gx as f32 * TILE_SIZE + TILE_SIZE / 2.0,
                gy as f32 * TILE_SIZE + TILE_SIZE / 2.0,
            );
            commands.spawn((
                Sprite::from_color(color, Vec2::new(TILE_SIZE - 1.0, TILE_SIZE - 1.0)),
                Transform::from_xyz(wx, wy, 0.0),
                GridTile { gx, gy },
            ));
        }
    }
}

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(5.0),
            left: Val::Px(10.0),
            ..default()
        },
        HudText,
    ));
}

pub fn spawn_http_server(engine: Res<GameEngineRes>) {
    let shared = engine.0.clone();
    std::thread::spawn(move || {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(crate::server::run_server(shared));
    });
}

// ── Update Systems (chained in order) ──────────────────────────────

pub fn tick_engine(
    engine: Res<GameEngineRes>,
    mut snapshot: ResMut<SnapshotRes>,
    time: Res<Time>,
) {
    let mut eng = engine.0.lock().unwrap();
    eng.tick(time.delta_secs());
    snapshot.0 = eng.snapshot();
}

pub fn handle_keyboard_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut selected: ResMut<SelectedTower>,
) {
    if keyboard.just_pressed(KeyCode::Digit1) {
        selected.0 = TowerType::Gatling;
    } else if keyboard.just_pressed(KeyCode::Digit2) {
        selected.0 = TowerType::Sniper;
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        selected.0 = TowerType::Cannon;
    }
}

pub fn handle_mouse_input(
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    engine: Res<GameEngineRes>,
    selected: Res<SelectedTower>,
) {
    let window = windows.single();
    if let Some(cursor_pos) = window.cursor_position() {
        if mouse.just_pressed(MouseButton::Left) {
            if let Some((gx, gy)) = cursor_to_grid(cursor_pos) {
                let mut eng = engine.0.lock().unwrap();
                eng.push_event(GameEvent::PlaceTower {
                    x: gx,
                    y: gy,
                    tower_type: selected.0,
                });
            }
        }
        if mouse.just_pressed(MouseButton::Right) {
            if let Some((gx, gy)) = cursor_to_grid(cursor_pos) {
                let mut eng = engine.0.lock().unwrap();
                eng.push_event(GameEvent::UpgradeTower { x: gx, y: gy });
            }
        }
    }
}

pub fn update_grid_tiles(
    snapshot: Res<SnapshotRes>,
    mut tiles: Query<(&GridTile, &mut Sprite)>,
) {
    for (tile, mut sprite) in &mut tiles {
        sprite.color = tile_color(snapshot.0.grid[tile.gy][tile.gx]);
    }
}

pub fn update_dynamic_entities(
    mut commands: Commands,
    snapshot: Res<SnapshotRes>,
    dynamic_entities: Query<Entity, With<DynamicEntity>>,
    shared: Res<SharedAssets>,
) {
    // Despawn all dynamic entities from the previous frame
    for entity in &dynamic_entities {
        commands.entity(entity).despawn();
    }

    let snap = &snapshot.0;

    // Spawn towers as colored rectangles
    for tower in &snap.towers {
        let color = tower_color(tower);
        let (wx, wy) = grid_to_world(
            tower.pos.x as f32 * TILE_SIZE + TILE_SIZE / 2.0,
            tower.pos.y as f32 * TILE_SIZE + TILE_SIZE / 2.0,
        );
        commands.spawn((
            Sprite::from_color(color, Vec2::new(TILE_SIZE - 8.0, TILE_SIZE - 8.0)),
            Transform::from_xyz(wx, wy, 1.0),
            DynamicEntity,
        ));

        // Level indicator dots
        for lvl in 0..tower.level {
            let dot_px_x = tower.pos.x as f32 * TILE_SIZE + 8.0 + lvl as f32 * 8.0;
            let dot_px_y = tower.pos.y as f32 * TILE_SIZE + TILE_SIZE - 6.0;
            let (dwx, dwy) = grid_to_world(dot_px_x, dot_px_y);
            commands.spawn((
                Mesh2d(shared.dot_mesh.clone()),
                MeshMaterial2d(shared.dot_mat.clone()),
                Transform::from_xyz(dwx, dwy, 2.0),
                DynamicEntity,
            ));
        }
    }

    // Spawn enemies as red circles
    for enemy in &snap.enemies {
        let (ex, ey) = interpolate_path(&snap.path, enemy.path_index);
        let (wx, wy) = grid_to_world(ex * TILE_SIZE, ey * TILE_SIZE);
        commands.spawn((
            Mesh2d(shared.enemy_mesh.clone()),
            MeshMaterial2d(shared.enemy_mat.clone()),
            Transform::from_xyz(wx, wy, 3.0),
            DynamicEntity,
        ));
    }

    // Spawn projectiles as small circles (yellow or orange for splash)
    for proj in &snap.projectiles {
        let mat = if proj.splash_radius > 0.0 {
            shared.proj_orange_mat.clone()
        } else {
            shared.proj_yellow_mat.clone()
        };
        let (wx, wy) = grid_to_world(proj.x * TILE_SIZE, proj.y * TILE_SIZE);
        commands.spawn((
            Mesh2d(shared.projectile_mesh.clone()),
            MeshMaterial2d(mat),
            Transform::from_xyz(wx, wy, 4.0),
            DynamicEntity,
        ));
    }
}

pub fn update_hud(
    snapshot: Res<SnapshotRes>,
    selected: Res<SelectedTower>,
    mut hud_query: Query<&mut Text, With<HudText>>,
) {
    let selected_name = match selected.0 {
        TowerType::Gatling => "Gatling (50g)",
        TowerType::Sniper => "Sniper (75g)",
        TowerType::Cannon => "Cannon (80g)",
    };
    let snap = &snapshot.0;
    if let Ok(mut text) = hud_query.get_single_mut() {
        **text = format!(
            "Wave: {} | Gold: {} | Lives: {} | Tower: {} [1/2/3] | Right-click to upgrade",
            snap.wave, snap.gold, snap.lives, selected_name
        );
    }
}

// ── Helper Functions ───────────────────────────────────────────────

/// Convert pixel coordinates (top-left origin, Y-down) to Bevy world coordinates (center origin, Y-up).
fn grid_to_world(x_px: f32, y_px: f32) -> (f32, f32) {
    let world_x = x_px - (GRID_WIDTH as f32 * TILE_SIZE) / 2.0;
    let world_y = ((GRID_HEIGHT as f32 * TILE_SIZE) / 2.0) - y_px;
    (world_x, world_y)
}

/// Convert window cursor position to grid coordinates, accounting for the HUD offset.
fn cursor_to_grid(cursor_pos: Vec2) -> Option<(usize, usize)> {
    let x = cursor_pos.x;
    let y = cursor_pos.y - HUD_HEIGHT;
    if y < 0.0 {
        return None;
    }
    let gx = (x / TILE_SIZE) as usize;
    let gy = (y / TILE_SIZE) as usize;
    if gx < GRID_WIDTH && gy < GRID_HEIGHT {
        Some((gx, gy))
    } else {
        None
    }
}

fn tile_color(tile: TileType) -> Color {
    match tile {
        TileType::Path => Color::srgb(0.8, 0.8, 0.7),
        TileType::Buildable => Color::srgb(0.5, 0.7, 0.5),
        TileType::Blocked => Color::srgb(0.3, 0.3, 0.3),
    }
}

fn tower_color(tower: &Tower) -> Color {
    let (r, g, b) = match tower.tower_type {
        TowerType::Gatling => (0.2, 0.4, 0.9),
        TowerType::Sniper => (0.2, 0.8, 0.3),
        TowerType::Cannon => (0.9, 0.5, 0.1),
    };
    let boost = (tower.level - 1) as f32 * 0.15;
    Color::srgb(
        (r + boost).min(1.0),
        (g + boost).min(1.0),
        (b + boost).min(1.0),
    )
}

fn interpolate_path(path: &[Position], index: f32) -> (f32, f32) {
    let i = index.floor() as usize;
    let frac = index - index.floor();

    if i + 1 >= path.len() {
        let p = path.last().unwrap();
        return (p.x as f32 + 0.5, p.y as f32 + 0.5);
    }

    let a = &path[i];
    let b = &path[i + 1];
    let x = a.x as f32 + (b.x as f32 - a.x as f32) * frac + 0.5;
    let y = a.y as f32 + (b.y as f32 - a.y as f32) * frac + 0.5;
    (x, y)
}
