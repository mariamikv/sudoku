package io.github.mariamikv.sudoku.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.mariamikv.sudoku.R
import io.github.mariamikv.sudoku.ui.theme.LocalSudokuColors
import io.github.mariamikv.sudoku.ui.theme.Space

/**
 * app-shell "Privacy Policy Screen": the app collects nothing, makes no
 * network requests, and keeps only the game save and the theme choice on the
 * device. The date and contact address are filled in before release.
 */
@Composable
fun PrivacyScreen(onBack: () -> Unit) {
    val c = LocalSudokuColors.current
    Surface(color = c.background, contentColor = c.textGiven, modifier = Modifier.fillMaxSize().testTag("privacy_screen")) {
        Column(Modifier.fillMaxSize().safeDrawingPadding()) {
            Row(Modifier.heightIn(min = 64.dp).padding(horizontal = Space.s2), verticalAlignment = Alignment.CenterVertically) {
                TextButton(onClick = onBack, modifier = Modifier.testTag("back")) {
                    Icon(painterResource(R.drawable.ic_back), contentDescription = null, tint = c.textGiven)
                    Text(stringResource(R.string.home), color = c.textGiven, modifier = Modifier.padding(start = Space.s1))
                }
            }
            Column(
                Modifier
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = Space.s5, vertical = Space.s2)
                    .widthIn(max = 680.dp),
                verticalArrangement = Arrangement.spacedBy(Space.s3),
            ) {
                Text(
                    stringResource(R.string.privacy_policy),
                    style = MaterialTheme.typography.headlineLarge,
                    modifier = Modifier.semantics { heading() },
                )
                Text(stringResource(R.string.privacy_effective), style = MaterialTheme.typography.bodyMedium, color = c.textMuted)
                Text(stringResource(R.string.privacy_intro), style = MaterialTheme.typography.bodyLarge)
                Section(R.string.privacy_collect_title, R.string.privacy_collect_body)
                Section(R.string.privacy_device_title, R.string.privacy_device_body)
                Section(R.string.privacy_contact_title, R.string.privacy_contact_body)
            }
        }
    }
}

@Composable
private fun Section(title: Int, body: Int) {
    Text(
        stringResource(title),
        style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold),
        modifier = Modifier.padding(top = Space.s3).semantics { heading() },
    )
    Text(stringResource(body), style = MaterialTheme.typography.bodyLarge)
}
