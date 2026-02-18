use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;

use crate::engine::game::GameEngine;
use crate::engine::types::{GameEvent, GameSnapshot, TowerType};

type SharedEngine = Arc<Mutex<GameEngine>>;

#[derive(Deserialize)]
pub struct PlaceTowerRequest {
    pub x: usize,
    pub y: usize,
    pub tower_type: TowerType,
}

#[derive(Deserialize)]
pub struct UpgradeTowerRequest {
    pub x: usize,
    pub y: usize,
}

async fn get_state(State(engine): State<SharedEngine>) -> Json<GameSnapshot> {
    let engine = engine.lock().unwrap();
    Json(engine.snapshot())
}

async fn place_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<PlaceTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::PlaceTower {
        x: req.x,
        y: req.y,
        tower_type: req.tower_type,
    });
    StatusCode::ACCEPTED
}

async fn upgrade_tower(
    State(engine): State<SharedEngine>,
    Json(req): Json<UpgradeTowerRequest>,
) -> StatusCode {
    let mut engine = engine.lock().unwrap();
    engine.push_event(GameEvent::UpgradeTower { x: req.x, y: req.y });
    StatusCode::ACCEPTED
}

pub async fn run_server(engine: SharedEngine) {
    let app = Router::new()
        .route("/state", get(get_state))
        .route("/tower", post(place_tower))
        .route("/tower/upgrade", post(upgrade_tower))
        .with_state(engine);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001")
        .await
        .expect("failed to bind HTTP server");
    println!("HTTP server listening on http://127.0.0.1:3001");
    axum::serve(listener, app).await.expect("server error");
}
