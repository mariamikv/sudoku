package io.github.mariamikv.sudoku.ui

import androidx.annotation.DrawableRes
import androidx.annotation.StringRes
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.settings.ThemePreference
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Radius
import io.github.mariamikv.sudoku.ui.theme.Space

/**
 * app-shell "Settings Sheet": the theme (System / Light / Dark, a radio group
 * with a check mark on the choice), the play counts switch, and the About rows,
 * which hand over to other apps. [sharingPlayCounts] is `null` in builds without a
 * counter address, which have no switch. The theme applies at once. Close, the scrim, a swipe down or Back close
 * the sheet.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SettingsSheet(
    theme: ThemePreference,
    onTheme: (ThemePreference) -> Unit,
    sharingPlayCounts: Boolean?,
    onSharePlayCounts: (Boolean) -> Unit,
    onRate: () -> Unit,
    onShare: () -> Unit,
    onFeedback: () -> Unit,
    onPrivacy: () -> Unit,
    onClose: () -> Unit,
) {
    val c = LocalSudokuColors.current
    ModalBottomSheet(
        onDismissRequest = onClose,
        sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true),
        shape = RoundedCornerShape(topStart = Radius.sheet, topEnd = Radius.sheet),
        containerColor = c.surface,
        contentColor = c.textGiven,
        scrimColor = c.scrim,
        modifier = Modifier.testTag("settings_sheet"),
    ) {
        Column(
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .navigationBarsPadding()
                .padding(start = Space.s4, end = Space.s4, bottom = Space.s6),
            verticalArrangement = Arrangement.spacedBy(Space.s4),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    stringResource(R.string.settings),
                    style = MaterialTheme.typography.titleLarge,
                    modifier = Modifier.weight(1f).padding(start = Space.s1).semantics { heading() },
                )
                IconButton(onClick = onClose, modifier = Modifier.testTag("settings_close")) {
                    Icon(
                        painterResource(R.drawable.ic_close),
                        contentDescription = stringResource(R.string.close),
                        tint = c.textMuted,
                    )
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
                SectionLabel(stringResource(R.string.theme))
                ThemeControl(theme, onTheme)
            }

            if (sharingPlayCounts != null) {
                Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
                    SectionLabel(stringResource(R.string.privacy))
                    PlayCountsSwitch(sharingPlayCounts, onSharePlayCounts)
                }
            }

            Column(verticalArrangement = Arrangement.spacedBy(Space.s2)) {
                SectionLabel(stringResource(R.string.about))
                AboutRow(R.drawable.ic_star, R.string.rate_app, "rate", onRate)
                AboutRow(R.drawable.ic_share, R.string.share_app, "share", onShare)
                AboutRow(R.drawable.ic_mail, R.string.send_feedback, "feedback", onFeedback)
                AboutRow(R.drawable.ic_shield, R.string.privacy_policy, "privacy", onPrivacy)
            }
        }
    }
}

/** The play counts choice: the whole card is one switch, read out with its explanation. */
@Composable
private fun PlayCountsSwitch(on: Boolean, onChange: (Boolean) -> Unit) {
    val c = LocalSudokuColors.current
    val shape = RoundedCornerShape(16.dp)
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clip(shape)
            .background(c.raised)
            .border(1.dp, c.rule, shape)
            .toggleable(value = on, role = Role.Switch, onValueChange = onChange)
            .padding(start = Space.s4, end = Space.s3, top = Space.s3, bottom = Space.s3)
            .testTag("play_counts"),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.s3),
    ) {
        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(Space.s1)) {
            Text(
                stringResource(R.string.play_counts),
                style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.Medium),
            )
            Text(
                stringResource(R.string.play_counts_hint),
                style = MaterialTheme.typography.bodyMedium,
                color = c.textMuted,
            )
        }
        Switch(
            checked = on,
            onCheckedChange = null, // the card takes the taps
            colors = SwitchDefaults.colors(
                checkedThumbColor = c.onPrimary,
                checkedTrackColor = c.primary,
                checkedBorderColor = c.primary,
                uncheckedThumbColor = c.handle,
                uncheckedTrackColor = c.track,
                uncheckedBorderColor = c.handle,
            ),
        )
    }
}

/** One About row: icon, label and chevron on a raised card. */
@Composable
private fun AboutRow(@DrawableRes icon: Int, @StringRes label: Int, tag: String, onClick: () -> Unit) {
    val c = LocalSudokuColors.current
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(16.dp),
        color = c.raised,
        border = BorderStroke(1.dp, c.rule),
        modifier = Modifier.fillMaxWidth().heightIn(min = 56.dp).testTag(tag),
    ) {
        Row(
            Modifier.padding(start = Space.s4, end = Space.s3, top = Space.s3, bottom = Space.s3),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(Space.s3),
        ) {
            Icon(painterResource(icon), contentDescription = null, tint = c.textMuted, modifier = Modifier.size(22.dp))
            Text(
                stringResource(label),
                style = MaterialTheme.typography.bodyLarge.copy(fontWeight = FontWeight.Medium),
                modifier = Modifier.weight(1f),
            )
            Icon(painterResource(R.drawable.ic_chevron), contentDescription = null, tint = c.textMuted)
        }
    }
}

@Composable
private fun SectionLabel(text: String) {
    Text(
        text,
        style = MaterialTheme.typography.titleSmall,
        color = LocalSudokuColors.current.textMuted,
        modifier = Modifier.padding(horizontal = Space.s1),
    )
}

/**
 * Segmented radio group; the choice has a raised fill, a 1.5dp primary
 * outline, a check mark and a semibold label (not colour alone). Stacks
 * vertically from 150 % font scale.
 */
@Composable
private fun ThemeControl(theme: ThemePreference, onTheme: (ThemePreference) -> Unit) {
    val c = LocalSudokuColors.current
    val stacked = LocalDensity.current.fontScale >= 1.5f
    val shape = RoundedCornerShape(12.dp)

    @Composable
    fun Option(option: ThemePreference, modifier: Modifier) {
        val on = option == theme
        Row(
            modifier
                .heightIn(min = 44.dp)
                .then(if (on) Modifier.background(c.surface, shape).border(1.5.dp, c.primary, shape) else Modifier)
                .clip(shape)
                .selectable(selected = on, role = Role.RadioButton, onClick = { onTheme(option) })
                .padding(horizontal = 10.dp, vertical = Space.s2)
                .testTag("theme_${option.name.lowercase()}"),
            horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (on) {
                Icon(painterResource(R.drawable.ic_check), contentDescription = null, modifier = Modifier.size(16.dp))
            }
            Text(
                themeLabel(option),
                style = MaterialTheme.typography.bodyMedium.copy(
                    fontSize = MaterialTheme.typography.bodyMedium.fontSize * 1.07f,
                    fontWeight = if (on) FontWeight.SemiBold else FontWeight.Medium,
                ),
                color = if (on) c.textGiven else c.textMuted,
            )
        }
    }

    val track = Modifier
        .fillMaxWidth()
        .background(c.track, RoundedCornerShape(16.dp))
        .padding(Space.s1)
        .selectableGroup()
    if (stacked) {
        Column(track, verticalArrangement = Arrangement.spacedBy(Space.s1)) {
            for (option in ThemePreference.entries) Option(option, Modifier.fillMaxWidth())
        }
    } else {
        Row(track, horizontalArrangement = Arrangement.spacedBy(Space.s1)) {
            for (option in ThemePreference.entries) Option(option, Modifier.weight(1f))
        }
    }
}

@Composable
private fun themeLabel(option: ThemePreference): String = stringResource(
    when (option) {
        ThemePreference.SYSTEM -> R.string.theme_system
        ThemePreference.LIGHT -> R.string.theme_light
        ThemePreference.DARK -> R.string.theme_dark
    },
)
