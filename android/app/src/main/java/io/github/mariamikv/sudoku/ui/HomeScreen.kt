package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.HomeOffer
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.ui.components.AppMark
import io.github.mariamikv.sudoku.ui.components.PrimaryButton
import io.github.mariamikv.sudoku.ui.components.SecondaryButton
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Space
import io.github.mariamikv.sudoku.ui.theme.SudokuType

/**
 * Home (app-shell spec): the mark and wordmark, then Resume + New Game while a
 * game is in progress, otherwise only New Game. [offer] is `null` while the
 * save is being opened (the splash screen covers that time).
 */
@Composable
fun HomeScreen(
    offer: HomeOffer?,
    onResume: () -> Unit,
    onNewGame: () -> Unit,
    onSettings: (() -> Unit)?,
) {
    val c = LocalSudokuColors.current
    Surface(color = c.background, contentColor = c.textGiven, modifier = Modifier.fillMaxSize()) {
        Column(
            Modifier
                .fillMaxSize()
                .safeDrawingPadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = Space.s5, vertical = Space.s4),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(Modifier.fillMaxWidth().height(48.dp), horizontalArrangement = Arrangement.End) {
                if (onSettings != null) {
                    IconButton(onClick = onSettings, modifier = Modifier.testTag("settings")) {
                        Icon(
                            painterResource(R.drawable.ic_settings),
                            contentDescription = stringResource(R.string.settings),
                            tint = c.textGiven,
                        )
                    }
                }
            }
            Spacer(Modifier.weight(1f))
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(18.dp),
                modifier = Modifier.padding(vertical = Space.s7),
            ) {
                AppMark(Modifier.size(88.dp).clearAndSetSemantics {})
                Text(
                    stringResource(R.string.app_name),
                    style = SudokuType.wordmark,
                    modifier = Modifier.semantics { heading() },
                )
            }
            Spacer(Modifier.weight(1f))
            Box(Modifier.widthIn(max = 480.dp).fillMaxWidth()) {
                Column(verticalArrangement = Arrangement.spacedBy(Space.s3)) {
                    when (offer) {
                        is HomeOffer.Resume -> {
                            val level = difficultyLabel(offer.level)
                            val description = stringResource(R.string.home_resume_description, level, offer.filled)
                            PrimaryButton(
                                text = stringResource(R.string.home_resume),
                                subtitle = stringResource(R.string.home_resume_progress, level, offer.filled),
                                onClick = onResume,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .testTag("home_resume")
                                    .clearAndSetSemantics { contentDescription = description },
                            )
                            SecondaryButton(
                                text = stringResource(R.string.new_game),
                                onClick = onNewGame,
                                modifier = Modifier.fillMaxWidth().testTag("home_new_game"),
                            )
                        }
                        HomeOffer.NewGameOnly -> PrimaryButton(
                            text = stringResource(R.string.new_game),
                            onClick = onNewGame,
                            modifier = Modifier.fillMaxWidth().testTag("home_new_game"),
                        )
                        null -> Spacer(Modifier.height(56.dp))
                    }
                }
            }
        }
    }
}
