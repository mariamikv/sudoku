package io.github.mariamikv.sudoku

import android.app.Application
import io.github.mariamikv.sudoku.core.GameController

class SudokuApplication : Application() {
    /**
     * One Rust game per process. Opening it reads (or creates) `files/game.json`,
     * so the first access must happen off the main thread. [GameViewModel] does this.
     */
    val game: GameController by lazy { GameController(filesDir.absolutePath) }
}
