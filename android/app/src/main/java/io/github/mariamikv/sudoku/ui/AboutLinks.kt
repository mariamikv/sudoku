package io.github.mariamikv.sudoku.ui

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import io.github.mariamikv.sudoku.R

/*
 * The About rows that hand over to other apps (app-shell "Rate the App",
 * "Share the App", "Send Feedback"). The other app does any network work;
 * this one only connects for play counts (see playcounts/).
 */

/** The app's Google Play page. */
const val PLAY_LISTING_URL = "https://play.google.com/store/apps/details?id=io.github.mariamikv.sudoku"

/** The public contact address, the same as in the Privacy Policy and the store listing. */
const val CONTACT_EMAIL = "mariamikvant@gmail.com"

private const val PLAY_STORE_PACKAGE = "com.android.vending"

/** Opens the listing in the Play Store, else in the browser, else does nothing. */
fun openPlayListing(context: Context) {
    val listing = Intent(Intent.ACTION_VIEW, Uri.parse(PLAY_LISTING_URL))
    if (!context.tryStart(Intent(listing).setPackage(PLAY_STORE_PACKAGE))) context.tryStart(listing)
}

/** Opens the system share sheet with a short text that ends with the listing link. */
fun shareApp(context: Context) {
    val send = Intent(Intent.ACTION_SEND)
        .setType("text/plain")
        .putExtra(Intent.EXTRA_TEXT, context.getString(R.string.share_text, PLAY_LISTING_URL))
    context.tryStart(Intent.createChooser(send, null))
}

/**
 * Drafts an email to [CONTACT_EMAIL] whose subject names the app version; the
 * player writes and sends it. Without an email app a toast shows the address.
 */
fun sendFeedback(context: Context) {
    val version = context.packageManager.getPackageInfo(context.packageName, 0).versionName
    val subject = Uri.encode(context.getString(R.string.feedback_subject, version))
    if (!context.tryStart(Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:$CONTACT_EMAIL?subject=$subject")))) {
        Toast.makeText(context, context.getString(R.string.feedback_no_email_app, CONTACT_EMAIL), Toast.LENGTH_LONG).show()
    }
}

/** False when no installed app can take [intent]. */
private fun Context.tryStart(intent: Intent): Boolean = try {
    startActivity(intent)
    true
} catch (_: ActivityNotFoundException) {
    false
}
