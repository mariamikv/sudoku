package io.github.mariamikv.sudoku.ui

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri

/** app-shell "Privacy Policy Link": the hosted policy, the same URL as the store listing. */
const val PRIVACY_POLICY_URL = "https://mariamikv.github.io/sudoku-privacy-policy/"

/**
 * Opens the Privacy Policy in the browser. The browser fetches the page, so the
 * app itself needs no internet permission. Returns false (and does nothing)
 * when no app can open web links.
 */
fun openPrivacyPolicy(context: Context): Boolean = try {
    context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(PRIVACY_POLICY_URL)))
    true
} catch (_: ActivityNotFoundException) {
    false
}
