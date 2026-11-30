package io.github.mariamikv.sudoku.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.NavDestination.Companion.hasRoute
import io.github.mariamikv.sudoku.GameViewModel
import io.github.mariamikv.sudoku.core.GameStatus
import kotlinx.serialization.Serializable

/** Screens (app-shell spec, "Navigation"). Every launch starts on Home. */
@Serializable data object HomeRoute

@Serializable data object GameRoute

@Serializable data object PrivacyRoute

/**
 * The app: Home, Game and Privacy Policy, plus the level sheet, which Home and
 * Game share. The view model holds the game; navigation is UI state only.
 */
@Composable
fun SudokuApp(viewModel: GameViewModel, navController: NavHostController = rememberNavController()) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val backStack by navController.currentBackStackEntryAsState()
    val onHome = backStack?.destination?.hasRoute(HomeRoute::class) ?: true

    NavHost(navController, startDestination = HomeRoute) {
        composable<HomeRoute> {
            HomeScreen(
                offer = state.homeOffer,
                onResume = { navController.navigate(GameRoute) { launchSingleTop = true } },
                onNewGame = viewModel::openLevelSheet,
                onSettings = null,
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
