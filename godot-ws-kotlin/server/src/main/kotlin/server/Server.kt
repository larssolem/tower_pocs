package server

import engine.GameEngine
import engine.GameEvent
import engine.GameSnapshot
import engine.TowerType
import io.ktor.http.*
import io.ktor.serialization.kotlinx.json.*
import io.ktor.server.application.*
import io.ktor.server.plugins.contentnegotiation.*
import io.ktor.server.request.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import io.ktor.server.websocket.*
import io.ktor.websocket.*
import kotlinx.coroutines.*
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlin.time.Duration.Companion.seconds

@Serializable
data class PlaceTowerRequest(val x: Int, val y: Int, val towerType: TowerType = TowerType.GATLING)

@Serializable
data class UpgradeTowerRequest(val x: Int, val y: Int)

@Serializable
data class GameAction(val type: String, val x: Int = 0, val y: Int = 0, val towerType: TowerType = TowerType.GATLING)

fun Application.module(engine: GameEngine) {
    install(ContentNegotiation) { json() }
    install(WebSockets) {
        pingPeriod = 15.seconds
        timeout = 15.seconds
        maxFrameSize = Long.MAX_VALUE
    }

    routing {
        // REST endpoints (for debugging)
        get("/state") {
            call.respond(engine.snapshot())
        }
        post("/tower") {
            val req = call.receive<PlaceTowerRequest>()
            engine.pushEvent(GameEvent.PlaceTower(req.x, req.y, req.towerType))
            call.respond(HttpStatusCode.Accepted)
        }
        post("/tower/upgrade") {
            val req = call.receive<UpgradeTowerRequest>()
            engine.pushEvent(GameEvent.UpgradeTower(req.x, req.y))
            call.respond(HttpStatusCode.Accepted)
        }

        // WebSocket endpoint
        webSocket("/ws") {
            val json = Json { encodeDefaults = true }

            // Coroutine: push state at ~60Hz
            val pushJob = launch {
                while (isActive) {
                    val snapshot = engine.snapshot()
                    val text = json.encodeToString(GameSnapshot.serializer(), snapshot)
                    send(Frame.Text(text))
                    delay(16) // ~60Hz
                }
            }

            // Read incoming actions from client
            try {
                for (frame in incoming) {
                    if (frame is Frame.Text) {
                        val text = frame.readText()
                        val action = json.decodeFromString<GameAction>(text)
                        when (action.type) {
                            "place_tower" -> engine.pushEvent(
                                GameEvent.PlaceTower(action.x, action.y, action.towerType)
                            )
                            "upgrade_tower" -> engine.pushEvent(
                                GameEvent.UpgradeTower(action.x, action.y)
                            )
                        }
                    }
                }
            } finally {
                pushJob.cancel()
            }
        }
    }
}
