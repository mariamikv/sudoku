package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.ui.components.PrimaryButton
import io.github.mariamikv.sudoku.ui.components.SecondaryButton
import io.github.mariamikv.sudoku.ui.components.TextAction
import io.github.mariamikv.sudoku.ui.components.TonalButton
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Radius
import io.github.mariamikv.sudoku.ui.theme.Space
import io.github.mariamikv.sudoku.ui.theme.SudokuType

/**
 * game-screen "End-of-Game Sheet": the result in a modal bottom sheet over the
 * frozen board. Solved: New Game (primary) and Home. Out of mistakes: Restart
 * (primary), New Game and Home. Buttons follow the core's available actions.
 * Swipe, scrim or Back close it ([onDismiss]). A win is announced and focus
 * moves to New Game.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ResultSheet(
    snapshot: GameSnapshot,
    onRestart: () -> Unit,
    onNewGame: () -> Unit,
    onHome: () -> Unit,
    onDismiss: () -> Unit,
) {
    val c = LocalSudokuColors.current
    val won = snapshot.status == GameStatus.WON
    val primaryFocus = remember { FocusRequester() }
    val view = LocalView.current
    val level = difficultyLabel(snapshot.difficulty)
    val mistakes = snapshot.mistakes.toInt()
    val announcement = if (won) {
        pluralStringResource(R.plurals.solved_announcement, mistakes, level, mistakes)
    } else {
        stringResource(R.string.lost_announcement, level)
    }
    LaunchedEffect(Unit) {
        @Suppress("DEPRECATION") // still the way to send a one-off announcement
        view.announceForAccessibility(announcement)
        runCatching { primaryFocus.requestFocus() }
    }
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = RoundedCornerShape(topStart = Radius.sheet, topEnd = Radius.sheet),
        containerColor = c.surface,
        contentColor = c.textGiven,
        scrimColor = c.scrim,
        modifier = Modifier.testTag(if (won) "solved_sheet" else "lost_sheet"),
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(start = Space.s5, end = Space.s5, top = Space.s1, bottom = Space.s6),
            verticalArrangement = Arrangement.spacedBy(Space.s5),
        ) {
            ResultHeader(snapshot)
            ResultTiles(snapshot)
            ResultButtons(snapshot, onRestart, onNewGame, onHome, primaryFocus)
        }
    }
}

/** Status mark beside the title and a one-line summary. */
@Composable
private fun ResultHeader(snapshot: GameSnapshot) {
    val c = LocalSudokuColors.current
    val won = snapshot.status == GameStatus.WON
    val accent = if (won) c.success else c.error
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Space.s4)) {
        Box(Modifier.size(48.dp).border(2.dp, accent, CircleShape), contentAlignment = Alignment.Center) {
            Icon(
                painterResource(if (won) R.drawable.ic_check else R.drawable.ic_close),
                contentDescription = null,
                tint = accent,
                modifier = Modifier.size(26.dp),
            )
        }
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            Text(
                stringResource(if (won) R.string.solved_title else R.string.lost_title),
                style = SudokuType.cardTitle,
                color = accent,
                modifier = Modifier.semantics { heading() },
            )
            Text(
                stringResource(if (won) R.string.solved_summary else R.string.lost_summary),
                style = MaterialTheme.typography.bodyMedium,
                color = c.textMuted,
            )
        }
    }
}

/** Two equal tiles: Level and Mistakes. */
@Composable
private fun ResultTiles(snapshot: GameSnapshot) {
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.s3)) {
        ResultTile(stringResource(R.string.result_level), difficultyLabel(snapshot.difficulty), Modifier.weight(1f))
        ResultTile(
            stringResource(R.string.result_mistakes),
            stringResource(R.string.result_mistakes_value, snapshot.mistakes.toInt(), snapshot.maxMistakes.toInt()),
            Modifier.weight(1f),
        )
    }
}

@Composable
private fun ResultTile(label: String, value: String, modifier: Modifier) {
    val c = LocalSudokuColors.current
    Column(
        modifier
            .background(c.note, RoundedCornerShape(Radius.key))
            .padding(horizontal = Space.s4, vertical = Space.s3),
        verticalArrangement = Arrangement.spacedBy(2.dp),
    ) {
        Text(label, style = MaterialTheme.typography.labelMedium, color = c.textMuted)
        Text(value, style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.SemiBold))
    }
}

/** The primary action full width, the others side by side below it. */
@Composable
private fun ResultButtons(
    snapshot: GameSnapshot,
    onRestart: () -> Unit,
    onNewGame: () -> Unit,
    onHome: () -> Unit,
    primaryFocus: FocusRequester,
) {
    val won = snapshot.status == GameStatus.WON
    val canRestart = GameAction.RESTART in snapshot.actions
    val canNewGame = GameAction.NEW_GAME in snapshot.actions
    val primary = Modifier.fillMaxWidth().focusRequester(primaryFocus)
    Column(verticalArrangement = Arrangement.spacedBy(Space.s3)) {
        if (won) {
            if (canNewGame) {
                PrimaryButton(stringResource(R.string.new_game), onClick = onNewGame, modifier = primary.testTag("card_new_game"))
            }
            SecondaryButton(stringResource(R.string.home), onClick = onHome, modifier = Modifier.fillMaxWidth().testTag("card_home"))
        } else {
            if (canRestart) {
                PrimaryButton(stringResource(R.string.restart), onClick = onRestart, modifier = primary.testTag("card_restart"))
            }
            Row(horizontalArrangement = Arrangement.spacedBy(Space.s3), verticalAlignment = Alignment.CenterVertically) {
                SecondaryButton(stringResource(R.string.home), onClick = onHome, modifier = Modifier.weight(1f).testTag("card_home"))
                if (canNewGame) {
                    SecondaryButton(stringResource(R.string.new_game), onClick = onNewGame, modifier = Modifier.weight(1f).testTag("card_new_game"))
                }
            }
        }
    }
}

/**
 * After the end-of-game sheet is dismissed: the same actions in place of the
 * number pad. Won: Home and New Game. Lost: Restart and New Game, Home below.
 */
@Composable
fun EndActions(snapshot: GameSnapshot, onRestart: () -> Unit, onNewGame: () -> Unit, onHome: () -> Unit) {
    val won = snapshot.status == GameStatus.WON
    val prefix = if (won) "won" else "lost"
    Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(Space.s3), verticalAlignment = Alignment.CenterVertically) {
            if (won) {
                TextAction(stringResource(R.string.home), onClick = onHome, modifier = Modifier.weight(1f).testTag("won_home"))
            } else if (GameAction.RESTART in snapshot.actions) {
                TextAction(stringResource(R.string.restart), onClick = onRestart, modifier = Modifier.weight(1f).testTag("lost_restart"))
            }
            if (GameAction.NEW_GAME in snapshot.actions) {
                TonalButton(stringResource(R.string.new_game), onClick = onNewGame, modifier = Modifier.weight(1f).testTag("${prefix}_new_game"))
            }
        }
        if (!won) {
            TextAction(stringResource(R.string.home), onClick = onHome, modifier = Modifier.fillMaxWidth().testTag("lost_home"))
        }
    }
}
