use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use utoipa_swagger_ui::SwaggerUi;

use crate::engine::game::GameEngine;
use crate::engine::types::{GameEvent, GameSnapshot, TowerType};

type SharedEngine = Arc<Mutex<GameEngine>>;

#[derive(Deserialize, ToSchema)]
pub struct PlaceTowerRequest {
    /// Grid x coordinate for the tower
    pub x: usize,
    /// Grid y coordinate for the tower
    pub y: usize,
    /// Tower type: Gatling, Sniper, or Cannon
    pub tower_type: TowerType,
}

#[derive(Deserialize, ToSchema)]
pub struct UpgradeTowerRequest {
    /// Grid x coordinate of the tower to upgrade
    pub x: usize,
    /// Grid y coordinate of the tower to upgrade
    pub y: usize,
}

#[derive(OpenApi)]
#[openapi(
    tags(
        (name = "game", description = "Tower Defence game API")
    )
)]
struct ApiDoc;

/// Get current game state
///
/// Returns a full snapshot of the current game state including grid, towers,
/// enemies, projectiles, gold, lives, and wave number.
#[utoipa::path(
    get,
    path = "/state",
    tag = "game",
    responses(
        (status = 200, description = "Current game state snapshot", body = GameSnapshot)
    )
)]
async fn get_state(State(engine): State<SharedEngine>) -> Json<GameSnapshot> {
    let engine = engine.lock().unwrap();
    Json(engine.snapshot())
}

/// Place a tower
///
/// Places a new tower of the specified type at the given grid coordinates.
/// The tile must be buildable and the player must have enough gold.
/// Tower costs: Gatling=50, Sniper=75, Cannon=80.
#[utoipa::path(
    post,
    path = "/tower",
    tag = "game",
    request_body = PlaceTowerRequest,
    responses(
        (status = 202, description = "Tower placement queued")
    )
)]
async fn place_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<PlaceTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::PlaceTower {
        x: req.x, y: req.y, tower_type: req.tower_type,
    });
    StatusCode::ACCEPTED
}

/// Upgrade a tower
///
/// Upgrades the tower at the specified grid coordinates. Max level is 3.
/// Upgrade cost = base_cost * current_level. Increases damage, range,
/// fire rate, and splash radius (for cannons).
#[utoipa::path(
    post,
    path = "/tower/upgrade",
    tag = "game",
    request_body = UpgradeTowerRequest,
    responses(
        (status = 202, description = "Tower upgrade queued")
    )
)]
async fn upgrade_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<UpgradeTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::UpgradeTower { x: req.x, y: req.y });
    StatusCode::ACCEPTED
}

pub fn create_router(engine: SharedEngine) -> axum::Router {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(get_state))
        .routes(routes!(place_tower))
        .routes(routes!(upgrade_tower))
        .with_state(engine)
        .split_for_parts();

    router.merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", api))
}

pub async fn run_server(engine: SharedEngine) {
    let app = create_router(engine);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("failed to bind HTTP server");
    println!("HTTP server listening on http://127.0.0.1:3001");
    println!("Swagger UI at http://127.0.0.1:3001/swagger-ui/");
    axum::serve(listener, app).await.expect("server error");
}
