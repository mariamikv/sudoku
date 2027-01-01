package io.github.mariamikv.sudoku.ui

import androidx.annotation.DrawableRes
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.core.Difficulty
import io.github.mariamikv.sudoku.ui.components.TextAction
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Radius
import io.github.mariamikv.sudoku.ui.theme.Space

/** The level name shown in the header, the sheet and the cards. */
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
 * game-screen "Level Sheet": "Choose difficulty", one row per level with a
 * description, nothing preselected, and Cancel. [replacing] is the level of
 * a game in progress, which a new game would replace: the sheet offers to
 * restart it ("Restart in the Level Sheet") and warns first. Cancel, the
 * scrim, a swipe down or Back close it.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LevelSheet(
    replacing: Difficulty?,
    onRestart: () -> Unit,
    onPick: (Difficulty) -> Unit,
    onCancel: () -> Unit,
) {
    val c = LocalSudokuColors.current
    ModalBottomSheet(
        onDismissRequest = onCancel,
        // Opens straight to fully expanded; long content scrolls.
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = RoundedCornerShape(topStart = Radius.sheet, topEnd = Radius.sheet),
        containerColor = c.surface,
        contentColor = c.textGiven,
        scrimColor = c.scrim,
        modifier = Modifier.testTag("level_sheet"),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(start = Space.s4, end = Space.s4, bottom = Space.s4),
            verticalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            Text(
                stringResource(R.string.level_sheet_title),
                style = MaterialTheme.typography.titleLarge,
                modifier = Modifier.padding(horizontal = Space.s1).semantics { heading() },
            )
            if (replacing != null) {
                val name = stringResource(R.string.level_restart)
                val hint = stringResource(R.string.level_restart_hint)
                SheetRow(
                    name = name,
                    hint = hint,
                    description = stringResource(R.string.level_restart_description, name, hint),
                    icon = R.drawable.ic_restart,
                    onClick = onRestart,
                    modifier = Modifier.testTag("restart"),
                )
                Row(
                    Modifier
                        .fillMaxWidth()
                        .background(c.note, RoundedCornerShape(Radius.key))
                        .padding(horizontal = 14.dp, vertical = Space.s3)
                        .testTag("level_warning"),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Icon(painterResource(R.drawable.ic_info), contentDescription = null, modifier = Modifier.size(18.dp))
                    Text(
                        stringResource(R.string.level_warning, difficultyLabel(replacing)),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
            }
            Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
                for (level in Difficulty.entries) {
                    LevelRow(level, onClick = { onPick(level) })
                }
            }
            TextAction(
                stringResource(R.string.cancel),
                onClick = onCancel,
                modifier = Modifier.fillMaxWidth().testTag("level_cancel"),
            )
        }
    }
}

@Composable
private fun LevelRow(level: Difficulty, onClick: () -> Unit) {
    val name = difficultyLabel(level)
    val hint = difficultyHint(level)
    SheetRow(
        name = name,
        hint = hint,
        description = stringResource(R.string.level_row_description, name, hint),
        icon = R.drawable.ic_chevron,
        onClick = onClick,
        modifier = Modifier.testTag("level_${level.name.lowercase()}").semantics { selected = false }, // none is preselected
    )
}

/** One target and one screen-reader stop: "Start Medium game. Fewer clues. …". */
@Composable
private fun SheetRow(
    name: String,
    hint: String,
    description: String,
    @DrawableRes icon: Int,
    onClick: () -> Unit,
    modifier: Modifier,
) {
    val c = LocalSudokuColors.current
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        color = c.raised,
        contentColor = c.textGiven,
        border = BorderStroke(1.dp, c.rule),
        modifier = modifier
            .fillMaxWidth()
            .heightIn(min = 72.dp)
            .clearAndSetSemantics {
                contentDescription = description
                role = Role.Button
                onClick { onClick(); true }
            },
    ) {
        Row(
            Modifier.padding(start = Space.s4, end = Space.s3, top = Space.s3, bottom = Space.s3),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(name, style = MaterialTheme.typography.titleMedium.copy(fontSize = MaterialTheme.typography.bodyLarge.fontSize))
                Text(hint, style = MaterialTheme.typography.bodyMedium, color = c.textMuted)
            }
            Box { Icon(painterResource(icon), contentDescription = null, tint = c.textMuted) }
        }
    }
}
