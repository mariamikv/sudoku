package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.github.mariamikv.sudoku.GameUiState
import io.github.mariamikv.sudoku.GameViewModel
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.core.WrongEntry
import kotlinx.coroutines.delay

/** How long a wrong digit stays visible in red. */
private const val ERROR_FLASH_MS = 800L

@Composable
fun GameRoute(viewModel: GameViewModel) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    GameScreen(
        state = state,
        onSelect = viewModel::select,
        onDigit = viewModel::enter,
        onRestart = viewModel::restart,
        onNewGame = viewModel::openLevelSheet,
        onPickLevel = viewModel::newGame,
        onDismissLevelSheet = viewModel::dismissLevelSheet,
    )
}

@Composable
fun GameScreen(
    state: GameUiState,
    onSelect: (Int) -> Unit,
    onDigit: (Int) -> Unit,
    onRestart: () -> Unit,
    onNewGame: () -> Unit,
    onPickLevel: (Difficulty) -> Unit,
    onDismissLevelSheet: () -> Unit,
) {
    Scaffold { padding ->
        val snapshot = state.snapshot
        if (snapshot == null) {
            Box(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
                CircularProgressIndicator()
            }
            return@Scaffold
        }

        val flash = rememberErrorFeedback(snapshot)
        val playing = snapshot.status == GameStatus.PLAYING
        val inputEnabled = playing && !state.generating

        val restartButton: @Composable (Modifier) -> Unit = { modifier ->
            if (playing && GameAction.RESTART in snapshot.actions) {
                OutlinedButton(
                    onClick = onRestart,
                    enabled = !state.generating,
                    modifier = modifier.testTag("restart"),
                ) { Text(stringResource(R.string.restart)) }
            }
        }

        BoxWithConstraints(Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.TopCenter) {
            if (maxWidth > maxHeight && maxWidth >= 480.dp) {
                // Landscape: the board on the left, the controls on the right.
                val boardSize = minOf(maxHeight - 24.dp, maxWidth * 0.55f)
                Row(
                    modifier = Modifier.fillMaxSize().padding(horizontal = 16.dp, vertical = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(24.dp, Alignment.CenterHorizontally),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Board(snapshot, flash, inputEnabled, onSelect, Modifier.size(boardSize))
                    Column(
                        modifier = Modifier.widthIn(max = 420.dp).verticalScroll(rememberScrollState()),
                        verticalArrangement = Arrangement.spacedBy(16.dp),
                    ) {
                        Header(snapshot, mistakeFlash = flash != null)
                        NumberPad(snapshot.remaining, enabled = inputEnabled, onDigit = onDigit)
                        restartButton(Modifier.align(Alignment.CenterHorizontally))
                    }
                }
            } else {
                // Portrait: one column. The board is square, so cap the width so it also
                // fits the height (split screen). The header, keypad and Restart need about 260 dp.
                val columnWidth = minOf(520.dp, maxWidth, (maxHeight - 260.dp).coerceAtLeast(280.dp))
                Column(
                    modifier = Modifier
                        .width(columnWidth)
                        .verticalScroll(rememberScrollState())
                        .padding(horizontal = 16.dp, vertical = 12.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    Header(snapshot, mistakeFlash = flash != null)
                    Board(snapshot, flash, enabled = inputEnabled, onSelect = onSelect)
                    NumberPad(snapshot.remaining, enabled = inputEnabled, onDigit = onDigit)
                    restartButton(Modifier.align(Alignment.CenterHorizontally))
                }
            }

            if (state.generating) {
                GeneratingOverlay()
            } else {
                if (state.levelSheetVisible) {
                    LevelSheet(
                        lastPicked = snapshot.lastDifficulty,
                        onPick = onPickLevel,
                        onCancel = onDismissLevelSheet,
                    )
                } else {
                    EndOfGameDialog(snapshot, onRestart, onNewGame)
                }
            }
        }
    }
}

@Composable
private fun Header(snapshot: GameSnapshot, mistakeFlash: Boolean) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Bottom) {
        Column(Modifier.weight(1f)) {
            Text(stringResource(R.string.app_name), style = MaterialTheme.typography.headlineMedium)
            Text(
                difficultyLabel(snapshot.difficulty),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.testTag("difficulty"),
            )
        }
        Text(
            text = stringResource(
                R.string.mistakes,
                snapshot.mistakes.toInt(),
                snapshot.maxMistakes.toInt(),
            ),
            style = MaterialTheme.typography.titleMedium,
            fontWeight = if (mistakeFlash) FontWeight.Bold else FontWeight.Normal,
            color = if (mistakeFlash) {
                MaterialTheme.colorScheme.error
            } else {
                MaterialTheme.colorScheme.onSurfaceVariant
            },
            modifier = Modifier.testTag("mistakes"),
        )
    }
}

/**
 * Fires once per wrong entry (keyed on `errorSeq`): vibrates, then returns the
 * wrong digit for [ERROR_FLASH_MS] so the board can show it in red. The last
 * handled sequence is saved, so rotation or recreation doesn't fire it again.
 */
@Composable
private fun rememberErrorFeedback(snapshot: GameSnapshot): WrongEntry? {
    val view = LocalView.current
    var handledSeq by rememberSaveable { mutableLongStateOf(snapshot.errorSeq.toLong()) }
    var flash by remember { mutableStateOf<WrongEntry?>(null) }
    val seq = snapshot.errorSeq.toLong()

    LaunchedEffect(seq) {
        if (seq == handledSeq) return@LaunchedEffect
        handledSeq = seq
        val error = snapshot.lastError ?: return@LaunchedEffect
        if (snapshot.status == GameStatus.LOST) Haptics.gameOver(view) else Haptics.mistake(view)
        flash = error
        delay(ERROR_FLASH_MS)
        flash = null
    }
    return flash
}

@Composable
private fun EndOfGameDialog(snapshot: GameSnapshot, onRestart: () -> Unit, onNewGame: () -> Unit) {
    val blocking = DialogProperties(dismissOnBackPress = false, dismissOnClickOutside = false)
    when (snapshot.status) {
        GameStatus.LOST -> AlertDialog(
            onDismissRequest = {},
            properties = blocking,
            title = { Text(stringResource(R.string.game_over_title)) },
            text = {
                val n = snapshot.maxMistakes.toInt()
                Text(pluralStringResource(R.plurals.game_over_text, n, n))
            },
            dismissButton = {
                TextButton(onClick = onRestart, modifier = Modifier.testTag("dialog_restart")) {
                    Text(stringResource(R.string.restart))
                }
            },
            confirmButton = {
                TextButton(onClick = onNewGame, modifier = Modifier.testTag("dialog_new_game")) {
                    Text(stringResource(R.string.new_game))
                }
            },
            modifier = Modifier.testTag("game_over_dialog"),
        )
        GameStatus.WON -> AlertDialog(
            onDismissRequest = {},
            properties = blocking,
            title = { Text(stringResource(R.string.won_title)) },
            text = { Text(stringResource(R.string.won_text)) },
            confirmButton = {
                TextButton(onClick = onNewGame, modifier = Modifier.testTag("dialog_new_game")) {
                    Text(stringResource(R.string.new_game))
                }
            },
            modifier = Modifier.testTag("won_dialog"),
        )
        GameStatus.PLAYING, GameStatus.NO_GAME -> Unit
    }
}

@Composable
private fun GeneratingOverlay() {
    Box(
        Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.scrim.copy(alpha = 0.32f)),
        contentAlignment = Alignment.Center,
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            CircularProgressIndicator()
            Spacer(Modifier.height(12.dp))
            Text(stringResource(R.string.generating), color = MaterialTheme.colorScheme.onSurface)
        }
    }
}
