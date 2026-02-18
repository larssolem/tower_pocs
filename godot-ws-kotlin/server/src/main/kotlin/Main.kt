import engine.GameEngine
import io.ktor.server.engine.*
import io.ktor.server.netty.*
import kotlinx.coroutines.*
import server.module

fun main() {
    val engine = GameEngine()

    // Game loop: tick engine at ~60Hz in a background coroutine
    val gameScope = CoroutineScope(Dispatchers.Default + SupervisorJob())
    gameScope.launch {
        var lastTime = System.nanoTime()
        while (isActive) {
            val now = System.nanoTime()
            val dt = ((now - lastTime) / 1_000_000_000.0).toFloat().coerceIn(0f, 0.1f)
            lastTime = now
            engine.tick(dt)
            delay(16) // ~60Hz
        }
    }

    // Start Ktor server
    embeddedServer(Netty, port = 8080) {
        module(engine)
    }.start(wait = true)
}
