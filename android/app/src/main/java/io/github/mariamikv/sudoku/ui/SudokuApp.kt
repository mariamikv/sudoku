package io.github.mariamikv.sudoku.ui

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavDestination.Companion.hasRoute
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import io.github.mariamikv.sudoku.GameViewModel
import io.github.mariamikv.sudoku.SettingsViewModel
import io.github.mariamikv.sudoku.core.GameStatus
import io.github.mariamikv.sudoku.playcounts.PlayCounts
import kotlinx.serialization.Serializable

/** Screens (app-shell spec, "Navigation"). Every launch starts on Home. */
@Serializable data object HomeRoute

@Serializable data object GameRoute

/**
 * The app: Home and Game, plus the level sheet (shared by Home and Game) and the
 * Settings sheet (from Home). The About rows in Settings open other apps (the
 * Play Store, the share sheet, email, the browser). The view models hold the
 * game and the theme choice; navigation and which sheet is open are UI state only.
 */
@Composable
fun SudokuApp(
    viewModel: GameViewModel,
    settings: SettingsViewModel,
    playCounts: PlayCounts,
    navController: NavHostController = rememberNavController(),
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val theme by settings.theme.collectAsStateWithLifecycle()
    val sharingPlayCounts by playCounts.sharing.collectAsStateWithLifecycle()
    var settingsOpen by rememberSaveable { mutableStateOf(false) }
    val backStack by navController.currentBackStackEntryAsState()
    val context = LocalContext.current
    val onHome = backStack?.destination?.hasRoute(HomeRoute::class) ?: true
    val still = rememberReduceMotion()

    NavHost(
        navController,
        startDestination = HomeRoute,
        enterTransition = { if (still) EnterTransition.None else gameEnters() },
        exitTransition = { if (still) ExitTransition.None else homeExits() },
        popEnterTransition = { if (still) EnterTransition.None else homeEnters() },
        popExitTransition = { if (still) ExitTransition.None else gameExits() },
        predictivePopEnterTransition = { edge -> if (still) EnterTransition.None else homeEnters(edge) },
        predictivePopExitTransition = { edge -> if (still) ExitTransition.None else gameExits(edge) },
    ) {
        composable<HomeRoute> {
            HomeScreen(
                offer = state.homeOffer,
                onResume = { navController.navigate(GameRoute) { launchSingleTop = true } },
                onNewGame = viewModel::openLevelSheet,
                onSettings = { settingsOpen = true },
            )
        }
        composable<GameRoute> {
            GameScreen(
                state = state,
                onBack = { navController.popBackStack(HomeRoute, inclusive = false) },
                onSelect = viewModel::select,
                onDigit = viewModel::enter,
                onErase = viewModel::erase,
                onRestart = viewModel::restart,
                onNewGame = viewModel::openLevelSheet,
            )
        }
    }

    if (settingsOpen) {
        SettingsSheet(
            theme = theme,
            onTheme = settings::setTheme,
            sharingPlayCounts = sharingPlayCounts,
            onSharePlayCounts = playCounts::setSharing,
            onRate = { openPlayListing(context) },
            onShare = { shareApp(context) },
            onFeedback = { sendFeedback(context) },
            onPrivacy = { openPrivacyPolicy(context) },
            onClose = { settingsOpen = false },
        )
    }

    if (state.levelSheetVisible) {
        val snapshot = state.snapshot ?: return
        LevelSheet(
            replacing = snapshot.difficulty.takeIf { snapshot.status == GameStatus.PLAYING },
            onPick = { level ->
                viewModel.newGame(level)
                if (onHome) navController.navigate(GameRoute) { launchSingleTop = true }
            },
            onCancel = viewModel::dismissLevelSheet,
        )
    }
}
