package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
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
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.GameAction
import io.github.mariamikv.sudoku.core.GameSnapshot
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.ui.components.PrimaryButton
import io.github.mariamikv.sudoku.ui.components.SecondaryButton
import io.github.mariamikv.sudoku.ui.components.TextAction
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Space
import io.github.mariamikv.sudoku.ui.theme.SudokuType

/**
 * game-screen "End-of-Game Cards": in place of the number pad when the game
 * ends. Solved: New Game (primary) and Home. Out of mistakes: Restart
 * (primary), New Game (secondary) and Home. The buttons follow the core's
 * available actions; Home is always there.
 */
@Composable
fun EndCard(
    snapshot: GameSnapshot,
    onRestart: () -> Unit,
    onNewGame: () -> Unit,
    onHome: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val c = LocalSudokuColors.current
    val won = snapshot.status == GameStatus.WON
    val accent = if (won) c.success else c.error
    val level = difficultyLabel(snapshot.difficulty)
    val mistakes = snapshot.mistakes.toInt()
    val summary = pluralStringResource(R.plurals.card_summary, mistakes, level, mistakes)
    val canRestart = GameAction.RESTART in snapshot.actions
    val canNewGame = GameAction.NEW_GAME in snapshot.actions

    val newGameFocus = remember { FocusRequester() }
    if (won) {
        val view = LocalView.current
        val announcement = pluralStringResource(R.plurals.solved_announcement, mistakes, level, mistakes)
        LaunchedEffect(Unit) {
            @Suppress("DEPRECATION") // still the way to send a one-off announcement
            view.announceForAccessibility(announcement)
            runCatching { newGameFocus.requestFocus() }
        }
    }

    Surface(
        color = c.surface,
        contentColor = c.textGiven,
        shape = RoundedCornerShape(24.dp),
        shadowElevation = if (c.isDark) 0.dp else 6.dp,
        border = if (c.isDark) androidx.compose.foundation.BorderStroke(1.dp, c.rule) else null,
        modifier = modifier.fillMaxWidth().testTag(if (won) "card_solved" else "card_lost"),
    ) {
        Column(
            Modifier.padding(start = 20.dp, end = 20.dp, top = 24.dp, bottom = 20.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Box(
                Modifier.size(48.dp).border(2.dp, accent, CircleShape),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    painterResource(if (won) R.drawable.ic_check else R.drawable.ic_close),
                    contentDescription = null,
                    tint = accent,
                    modifier = Modifier.size(26.dp),
                )
            }
            Text(
                stringResource(if (won) R.string.solved_title else R.string.lost_title),
                style = SudokuType.cardTitle,
                color = accent,
                modifier = Modifier.padding(top = Space.s2).semantics { heading() },
            )
            Text(
                summary,
                style = MaterialTheme.typography.bodyMedium.copy(fontSize = MaterialTheme.typography.bodyMedium.fontSize * 1.07f),
                color = c.textMuted,
                modifier = Modifier.padding(bottom = 14.dp),
            )
            val full = Modifier.fillMaxWidth()
            if (won) {
                if (canNewGame) {
                    PrimaryButton(
                        stringResource(R.string.new_game),
                        onClick = onNewGame,
                        modifier = full.focusRequester(newGameFocus).testTag("card_new_game"),
                    )
                }
            } else {
                if (canRestart) {
                    PrimaryButton(stringResource(R.string.restart), onClick = onRestart, modifier = full.testTag("card_restart"))
                }
                if (canNewGame) {
                    SecondaryButton(
                        stringResource(R.string.new_game),
                        onClick = onNewGame,
                        modifier = full.padding(top = Space.s2).testTag("card_new_game"),
                    )
                }
            }
            TextAction(stringResource(R.string.home), onClick = onHome, modifier = full.testTag("card_home"))
        }
    }
}
