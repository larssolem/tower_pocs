package server

import engine.GameEngine
import engine.GameEvent
import engine.TowerType
import io.ktor.http.*
import io.ktor.serialization.kotlinx.json.*
import io.ktor.server.application.*
import io.ktor.server.engine.*
import io.ktor.server.netty.*
import io.ktor.server.plugins.contentnegotiation.*
import io.ktor.server.plugins.openapi.*
import io.ktor.server.plugins.swagger.*
import io.ktor.server.request.*
import io.ktor.server.response.*
import io.ktor.server.routing.*
import kotlinx.serialization.Serializable

@Serializable
data class PlaceTowerRequest(val x: Int, val y: Int, val towerType: TowerType = TowerType.GATLING)

@Serializable
data class UpgradeTowerRequest(val x: Int, val y: Int)

fun startServer(engine: GameEngine) {
    embeddedServer(Netty, port = 3002) {
        install(ContentNegotiation) {
            json()
        }
        routing {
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
            openAPI(path = "openapi", swaggerFile = "openapi/documentation.yaml")
            swaggerUI(path = "swagger", swaggerFile = "openapi/documentation.yaml")
        }
    }.start(wait = false)
    println("HTTP server listening on http://127.0.0.1:3002")
    println("Swagger UI at http://127.0.0.1:3002/swagger")
}
