package io.github.mariamikv.sudoku

import android.app.Application
import io.github.mariamikv.sudoku.core.GameController
import io.github.mariamikv.sudoku.playcounts.HttpCounterConnection
import io.github.mariamikv.sudoku.playcounts.PlayCounts
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

class SudokuApplication : Application() {
    /**
     * One Rust game per process. Opening it reads (or creates) `files/game.json`,
     * so the first access must happen off the main thread. [GameViewModel] does this.
     */
    val game: GameController by lazy { GameController(filesDir.absolutePath) }

    /** Lives as long as the process, so leaving a screen doesn't cut off a message. */
    val playCounts: PlayCounts by lazy {
        PlayCounts(
            engineFactory = { game },
            connection = BuildConfig.PLAY_COUNTS_URL.takeIf { it.isNotEmpty() }
                ?.let { HttpCounterConnection(it, BuildConfig.VERSION_NAME) },
            appVersion = BuildConfig.VERSION_NAME,
            debug = BuildConfig.DEBUG,
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main),
        )
    }
}
