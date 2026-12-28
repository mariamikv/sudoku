package io.github.mariamikv.sudoku

import android.app.Instrumentation
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.MailTo
import android.view.accessibility.AccessibilityEvent
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createEmptyComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.test.core.app.ActivityScenario
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import java.util.concurrent.CopyOnWriteArrayList

/**
 * app-shell "Rate the App", "Share the App" and "Send Feedback": what each About
 * row in Settings hands to other apps, and what happens when no app can take it.
 * Launches are intercepted, so nothing leaves the app and no network is needed.
 */
@OptIn(ExperimentalTestApi::class)
@RunWith(AndroidJUnit4::class)
class AboutLinksTest {

    @get:Rule val compose = createEmptyComposeRule()

    private val instrumentation = InstrumentationRegistry.getInstrumentation()
    private val launches = CopyOnWriteArrayList<Intent>()

    /** Which launches fail, as if no installed app could take them. */
    @Volatile private var missing: (Intent) -> Boolean = { false }

    private val otherApps = object : Instrumentation.ActivityMonitor() {
        override fun onStartActivity(intent: Intent): Instrumentation.ActivityResult? {
            if (intent.component?.packageName == instrumentation.targetContext.packageName) return null
            launches += intent
            if (missing(intent)) throw ActivityNotFoundException("test: no app for $intent")
            return Instrumentation.ActivityResult(0, null) // blocks the real launch
        }
    }

    private lateinit var scenario: ActivityScenario<MainActivity>

    @Before
    fun openSettings() {
        scenario = ActivityScenario.launch(MainActivity::class.java)
        compose.waitUntilAtLeastOneExists(hasTestTag("settings"), TIMEOUT)
        compose.onNodeWithTag("settings").performClick()
        compose.waitUntilAtLeastOneExists(hasTestTag("settings_sheet"), TIMEOUT)
        instrumentation.addMonitor(otherApps)
    }

    @After
    fun close() {
        instrumentation.removeMonitor(otherApps)
        scenario.close()
    }

    private fun tap(row: String) {
        compose.onNodeWithTag(row).performScrollTo().performClick()
        compose.waitForIdle()
    }

    private fun assertSettingsStillOpen() = compose.onNodeWithTag("settings_sheet").assertExists()

    @Test
    fun aboutRowsAreInOrder() {
        val tops = listOf("rate", "share", "feedback", "privacy")
            .map { compose.onNodeWithTag(it).getBoundsInRoot().top }
        assertEquals(tops.sorted(), tops)
        assertEquals(4, tops.distinct().size)
    }

    @Test
    fun rateOpensTheListingInThePlayStore() {
        tap("rate")
        val intent = launches.single()
        assertEquals(Intent.ACTION_VIEW, intent.action)
        assertEquals("com.android.vending", intent.`package`)
        assertEquals(LISTING, intent.dataString)
        assertSettingsStillOpen()
    }

    @Test
    fun rateOpensTheBrowserWithoutThePlayStore() {
        missing = { it.`package` == "com.android.vending" }
        tap("rate")
        assertEquals(2, launches.size)
        val browser = launches.last()
        assertEquals(Intent.ACTION_VIEW, browser.action)
        assertNull(browser.`package`)
        assertEquals(LISTING, browser.dataString)
        assertSettingsStillOpen()
    }

    @Test
    fun rateKeepsSettingsOpenWhenNothingOpensLinks() {
        missing = { true }
        tap("rate")
        assertEquals(2, launches.size)
        assertSettingsStillOpen()
    }

    @Test
    fun shareOffersATextWithTheListingLink() {
        tap("share")
        val chooser = launches.single()
        assertEquals(Intent.ACTION_CHOOSER, chooser.action)
        @Suppress("DEPRECATION") // the typed overload needs API 33
        val send = chooser.getParcelableExtra<Intent>(Intent.EXTRA_INTENT)!!
        assertEquals(Intent.ACTION_SEND, send.action)
        assertEquals("text/plain", send.type)
        val text = send.getStringExtra(Intent.EXTRA_TEXT).orEmpty()
        assertTrue("ends with the link: $text", text.endsWith(" $LISTING"))
        assertSettingsStillOpen()
    }

    @Test
    fun feedbackDraftsAnEmailWithTheVersionAndNothingElse() {
        tap("feedback")
        val intent = launches.single()
        assertEquals(Intent.ACTION_SENDTO, intent.action)
        val mail = MailTo.parse(intent.dataString!!)
        assertEquals(CONTACT, mail.to)
        val target = instrumentation.targetContext
        val version = target.packageManager.getPackageInfo(target.packageName, 0).versionName
        assertEquals("Sudoku feedback (version $version)", mail.subject)
        assertNull(mail.body)
        assertSettingsStillOpen()
    }

    @Test
    fun feedbackShowsTheAddressWithoutAnEmailApp() {
        missing = { true }
        // Text toasts are drawn by the system; the accessibility event carries the text.
        val toast = instrumentation.uiAutomation.executeAndWaitForEvent(
            { tap("feedback") },
            { it.eventType == AccessibilityEvent.TYPE_NOTIFICATION_STATE_CHANGED },
            TIMEOUT,
        )
        assertTrue("shows the address: ${toast.text}", toast.text.joinToString(" ").contains(CONTACT))
        assertSettingsStillOpen()
    }

    private companion object {
        const val TIMEOUT = 10_000L
        const val LISTING = "https://play.google.com/store/apps/details?id=io.github.mariamikv.sudoku"
        const val CONTACT = "mariamikvant@gmail.com"
    }
}
