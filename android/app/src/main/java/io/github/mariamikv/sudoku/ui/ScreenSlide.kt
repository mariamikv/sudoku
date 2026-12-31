package io.github.mariamikv.sudoku.ui

import androidx.activity.BackEventCompat
import androidx.compose.animation.AnimatedContentTransitionScope
import androidx.compose.animation.AnimatedContentTransitionScope.SlideDirection
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.ui.unit.IntOffset

/**
 * Moving between Home and Game (app-shell spec, "Moving Between Screens"): the
 * game screen travels the full width over Home, which shifts a quarter of the
 * width underneath it. Nothing fades: both screens stay opaque, so neither the
 * other screen nor the window behind shows through.
 */
private const val SLIDE_MS = 300
private const val UNDERNEATH = 4 // Home moves 1/4 of the width.

private typealias Screens = AnimatedContentTransitionScope<*>

private fun slide(easing: Easing) = tween<IntOffset>(SLIDE_MS, easing = easing)

/** The game screen comes in over Home. */
fun Screens.gameEnters(): EnterTransition =
    slideIntoContainer(SlideDirection.Start, slide(FastOutSlowInEasing))

/** Home, while the game screen comes in over it. */
fun Screens.homeExits(): ExitTransition =
    slideOutOfContainer(SlideDirection.Start, slide(FastOutSlowInEasing)) { it / UNDERNEATH }

/** The game screen leaves; [swipeEdge] is set while the back swipe drags it. */
fun Screens.gameExits(swipeEdge: Int? = null): ExitTransition =
    slideOutOfContainer(backDirection(swipeEdge), slide(backEasing(swipeEdge)))

/** Home, while the game screen leaves. */
fun Screens.homeEnters(swipeEdge: Int? = null): EnterTransition =
    slideIntoContainer(backDirection(swipeEdge), slide(backEasing(swipeEdge))) { it / UNDERNEATH }

/** Back goes the way the finger moves; without a finger, the way the game screen came. */
private fun backDirection(swipeEdge: Int?): SlideDirection = when (swipeEdge) {
    BackEventCompat.EDGE_LEFT -> SlideDirection.Right
    BackEventCompat.EDGE_RIGHT -> SlideDirection.Left
    else -> SlideDirection.End
}

/** Linear under the finger, so the screen keeps up with it. */
private fun backEasing(swipeEdge: Int?): Easing = if (swipeEdge == null) FastOutSlowInEasing else LinearEasing
