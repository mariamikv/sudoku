package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.SheetValue
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.Difficulty

/** The level name shown in the header and the sheet. */
@Composable
fun difficultyLabel(level: Difficulty): String = stringResource(
    when (level) {
        Difficulty.EASY -> R.string.difficulty_easy
        Difficulty.MEDIUM -> R.string.difficulty_medium
        Difficulty.HARD -> R.string.difficulty_hard
    },
)

@Composable
private fun difficultyHint(level: Difficulty): String = stringResource(
    when (level) {
        Difficulty.EASY -> R.string.level_easy_hint
        Difficulty.MEDIUM -> R.string.level_medium_hint
        Difficulty.HARD -> R.string.level_hard_hint
    },
)

/**
 * Easy / Medium / Hard, opened from New Game. Tapping a level starts it.
 * [lastPicked] (from the core's snapshot) is shown filled and marked selected.
 * Cancel, back or swiping the sheet away returns to the popup it came from.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LevelSheet(
    lastPicked: Difficulty,
    onPick: (Difficulty) -> Unit,
    onCancel: () -> Unit,
) {
    ModalBottomSheet(
        onDismissRequest = onCancel,
        // Opens straight to fully expanded: there is no half-open state.
        sheetState = rememberBottomSheetState(
            initialValue = SheetValue.Hidden,
            enabledValues = setOf(SheetValue.Hidden, SheetValue.Expanded),
        ),
        modifier = Modifier.testTag("level_sheet"),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 24.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(stringResource(R.string.level_sheet_title), style = MaterialTheme.typography.titleLarge)
            for (level in Difficulty.entries) {
                LevelButton(level, isLastPicked = level == lastPicked, onClick = { onPick(level) })
            }
            TextButton(
                onClick = onCancel,
                modifier = Modifier.align(Alignment.End).testTag("level_cancel"),
            ) { Text(stringResource(R.string.cancel)) }
        }
    }
}

@Composable
private fun LevelButton(level: Difficulty, isLastPicked: Boolean, onClick: () -> Unit) {
    val modifier = Modifier
        .fillMaxWidth()
        .testTag("level_${level.name.lowercase()}")
        .semantics { selected = isLastPicked }
    val content: @Composable () -> Unit = {
        Column(Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
            Text(difficultyLabel(level), style = MaterialTheme.typography.titleMedium)
            Text(
                if (isLastPicked) {
                    "${difficultyHint(level)} · ${stringResource(R.string.level_last_picked)}"
                } else {
                    difficultyHint(level)
                },
                style = MaterialTheme.typography.bodySmall,
            )
        }
    }
    if (isLastPicked) {
        FilledTonalButton(onClick = onClick, modifier = modifier) { content() }
    } else {
        OutlinedButton(onClick = onClick, modifier = modifier) { content() }
    }
}
