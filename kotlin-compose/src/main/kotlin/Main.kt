import com.badlogic.gdx.backends.lwjgl3.Lwjgl3Application
import com.badlogic.gdx.backends.lwjgl3.Lwjgl3ApplicationConfiguration
import engine.GameEngine
import server.startServer
import ui.TowerDefenceGame

fun main() {
    val engine = GameEngine()
    startServer(engine)

    val config = Lwjgl3ApplicationConfiguration().apply {
        setTitle("Tower Defence - Kotlin + LibGDX")
        setWindowedMode(20 * 36, 15 * 36 + 24)
        setForegroundFPS(60)
    }
    Lwjgl3Application(TowerDefenceGame(engine), config)
}
