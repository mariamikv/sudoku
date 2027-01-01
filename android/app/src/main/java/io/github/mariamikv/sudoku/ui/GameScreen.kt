package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.keyframes
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.GameUiState
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.ui.components.NotesButton
import io.github.mariamikv.sudoku.ui.components.TonalButton
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Space

/**
 * The game screen (game-screen spec, "Game Screen Layout"): header, board,
 * then the number pad and actions. Portrait stacks them; landscape puts the
 * board on one side.
 */
@Composable
fun GameScreen(
    state: GameUiState,
    onBack: () -> Unit,
    onSelect: (Int) -> Unit,
    onDigit: (Int) -> Unit,
    onErase: () -> Unit,
    onToggleNotes: () -> Unit,
    onRestart: () -> Unit,
    onNewGame: () -> Unit,
) {
    val c = LocalSudokuColors.current
    Surface(color = c.background, contentColor = c.textGiven, modifier = Modifier.fillMaxSize()) {
        val snapshot = state.snapshot
        if (snapshot == null) {
            Box(Modifier.fillMaxSize(), contentAlignment = Alignment.Center) { CircularProgressIndicator() }
            return@Surface
        }
        val shake = rememberWrongEntryFeedback(snapshot)
        AnnounceNotes(snapshot)
        val playing = snapshot.status == GameStatus.PLAYING
        val inputEnabled = playing && !state.generating

        val ended = (snapshot.status == GameStatus.WON || snapshot.status == GameStatus.LOST) && !state.generating
        // The result sheet's own UI state: closed by the player until the status changes.
        var resultDismissed by rememberSaveable(snapshot.status) { mutableStateOf(false) }
        val controls: @Composable (Modifier) -> Unit = { modifier ->
            Column(modifier, verticalArrangement = Arrangement.spacedBy(Space.s4)) {
                if (ended) {
                    // Under the result sheet, and what stays once it is dismissed.
                    EndActions(snapshot, onRestart = onRestart, onNewGame = onNewGame, onHome = onBack)
                    return@Column
                }
                NumberPad(
                    snapshot.remaining,
                    notesMode = snapshot.notesMode,
                    enabled = inputEnabled,
                    onDigit = onDigit,
                    onErase = onErase,
                )
                if (playing) {
                    Row(horizontalArrangement = Arrangement.spacedBy(Space.s3)) {
                        NotesButton(
                            on = snapshot.notesMode,
                            onToggle = onToggleNotes,
                            enabled = !state.generating,
                            modifier = Modifier.weight(1f).testTag("notes"),
                        )
                        if (GameAction.NEW_GAME in snapshot.actions) {
                            TonalButton(
                                stringResource(R.string.new_game),
                                onClick = onNewGame,
                                enabled = !state.generating,
                                modifier = Modifier.weight(1f).testTag("new_game"),
                            )
                        }
                    }
                }
            }
        }

        BoxWithConstraints(Modifier.fillMaxSize().safeDrawingPadding()) {
            val board: @Composable (Modifier) -> Unit = { modifier ->
                Board(
                    snapshot = snapshot,
                    enabled = inputEnabled,
                    onSelect = onSelect,
                    onDigit = onDigit,
                    onErase = onErase,
                    onToggleNotes = onToggleNotes,
                    modifier = modifier,
                    shakeCell = shake.cell,
                    shakeOffset = shake.offset,
                )
            }
            if (maxWidth > maxHeight && maxWidth >= 480.dp) {
                // Landscape: the board on one side, header and controls on the other.
                val boardSize = minOf(maxHeight - 16.dp, maxWidth * 0.55f)
                Row(
                    Modifier.fillMaxSize().padding(Space.s2),
                    horizontalArrangement = Arrangement.spacedBy(Space.s6, Alignment.CenterHorizontally),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    board(Modifier.size(boardSize))
                    Column(
                        Modifier.widthIn(max = 420.dp).verticalScroll(rememberScrollState()),
                        verticalArrangement = Arrangement.spacedBy(Space.s3),
                    ) {
                        GameHeader(snapshot, onBack)
                        controls(Modifier.fillMaxWidth())
                    }
                }
            } else {
                // Portrait: the board is square, so cap its side so the pad and
                // buttons (about 300dp with the header) still fit the height.
                val full = minOf(maxWidth - Space.s4, 560.dp)
                val side = minOf(full, (maxHeight - 300.dp).coerceAtLeast(240.dp))
                Column(
                    Modifier.fillMaxSize().verticalScroll(rememberScrollState()),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    GameHeader(snapshot, onBack)
                    Spacer(Modifier.height(Space.s3))
                    board(Modifier.width(side))
                    Spacer(Modifier.height(Space.s6))
                    // Full width also under a narrower board, so the labels fit.
                    controls(Modifier.width(full).padding(horizontal = Space.s2).padding(bottom = Space.s4))
                }
            }
        }

        if (state.generating) GeneratingOverlay()

        // Hidden while the level sheet is open, so Cancel there brings it back.
        if (ended && !resultDismissed && !state.levelSheetVisible) {
            ResultSheet(
                snapshot = snapshot,
                onRestart = onRestart,
                onNewGame = onNewGame,
                onHome = onBack,
                onDismiss = { resultDismissed = true },
            )
        }
    }
}

/** Back to Home, the level as the title, and the mistakes pill (spec: "Mistakes Indicator"). */
@Composable
private fun GameHeader(snapshot: GameSnapshot, onBack: () -> Unit) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = 64.dp).padding(horizontal = Space.s2),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.weight(1f)) {
            IconButton(onClick = onBack, modifier = Modifier.testTag("back")) {
                Icon(painterResource(R.drawable.ic_back), contentDescription = stringResource(R.string.home))
            }
        }
        Text(
            difficultyLabel(snapshot.difficulty),
            style = MaterialTheme.typography.titleMedium,
            textAlign = TextAlign.Center,
            modifier = Modifier.semantics { heading() }.testTag("difficulty"),
        )
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterEnd) {
            MistakesPill(snapshot.mistakes.toInt(), snapshot.maxMistakes.toInt())
        }
    }
}

@Composable
fun MistakesPill(used: Int, limit: Int, modifier: Modifier = Modifier) {
    val c = LocalSudokuColors.current
    val label = stringResource(R.string.mistakes_label, used, limit)
    Row(
        modifier
            .padding(end = Space.s2)
            .heightIn(min = 32.dp)
            .background(c.surface, RoundedCornerShape(16.dp))
            .border(BorderStroke(1.dp, c.rule), RoundedCornerShape(16.dp))
            .padding(horizontal = Space.s3)
            .testTag("mistakes")
            .clearAndSetSemantics {
                contentDescription = label
                liveRegion = LiveRegionMode.Polite
            },
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.s2),
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy(Space.s1)) {
            repeat(limit) { k ->
                val dot = Modifier.size(8.dp)
                Box(
                    if (k < used) {
                        dot.background(c.error, CircleShape)
                    } else {
                        dot.border(1.5.dp, c.boardLineThin, CircleShape)
                    },
                )
            }
        }
        Text(
            stringResource(R.string.mistakes_short, used, limit),
            style = MaterialTheme.typography.titleSmall,
        )
    }
}

/** The cell to shake and its horizontal offset in px (read during layout, so no recomposition). */
class Shake(val cell: Int?, val offset: () -> Float)

/**
 * game-screen "Wrong Entry Feedback": once per wrong entry (keyed on
 * `errorSeq`, so rotation doesn't repeat it) a haptic, the announcement
 * "<digit> entered. Incorrect." and a 2x shake of the cell (240 ms), skipped
 * with reduced motion. The wrong digit itself stays drawn by the board.
 */
@Composable
private fun rememberWrongEntryFeedback(snapshot: GameSnapshot): Shake {
    val view = LocalView.current
    val reduceMotion = rememberReduceMotion()
    val density = LocalDensity.current
    val announcement = snapshot.lastError?.let { stringResource(R.string.wrong_announcement, it.digit.toInt()) }
    var handledSeq by rememberSaveable { mutableLongStateOf(snapshot.errorSeq.toLong()) }
    val offset = remember { Animatable(0f) }
    var cell by remember { mutableStateOf<Int?>(null) }
    val seq = snapshot.errorSeq.toLong()
    LaunchedEffect(seq) {
        if (seq == handledSeq) return@LaunchedEffect
        handledSeq = seq
        val error = snapshot.lastError ?: return@LaunchedEffect
        if (snapshot.status == GameStatus.LOST) Haptics.gameOver(view) else Haptics.mistake(view)
        @Suppress("DEPRECATION") // still the way to send a one-off announcement
        announcement?.let(view::announceForAccessibility)
        if (reduceMotion) return@LaunchedEffect
        cell = error.index.toInt()
        val px = with(density) { 6.dp.toPx() }
        offset.snapTo(0f)
        offset.animateTo(
            0f,
            keyframes {
                durationMillis = 240
                -px at 30
                px at 90
                -px * 0.6f at 150
                px * 0.6f at 200
            },
        )
        cell = null
    }
    return Shake(cell) { offset.value }
}

/**
 * add-notes "Notes and Screen Readers": says "Note 4 added" or "Note 4
 * removed" when the player writes a note. Tidying is not announced.
 */
@Composable
private fun AnnounceNotes(snapshot: GameSnapshot) {
    val view = LocalView.current
    var last by remember { mutableStateOf(snapshot) }
    val announcement = when (val change = noteChange(last, snapshot)) {
        is NoteChange.Added -> stringResource(R.string.note_added, change.digit)
        is NoteChange.Removed -> stringResource(R.string.note_removed, change.digit)
        NoteChange.Cleared -> stringResource(R.string.notes_cleared)
        null -> null
    }
    LaunchedEffect(snapshot) {
        last = snapshot
        @Suppress("DEPRECATION") // still the way to send a one-off announcement
        announcement?.let(view::announceForAccessibility)
    }
}

@Composable
private fun GeneratingOverlay() {
    val c = LocalSudokuColors.current
    Box(Modifier.fillMaxSize().background(c.scrim).testTag("generating"), contentAlignment = Alignment.Center) {
        Surface(color = c.surface, contentColor = c.textGiven, shape = RoundedCornerShape(20.dp)) {
            Column(Modifier.padding(Space.s6), horizontalAlignment = Alignment.CenterHorizontally) {
                CircularProgressIndicator(color = c.primary)
                Spacer(Modifier.height(Space.s3))
                Text(stringResource(R.string.generating), style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}
