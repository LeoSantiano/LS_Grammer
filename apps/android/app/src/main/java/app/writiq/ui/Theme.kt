package app.writiq.ui

import android.os.Build
import android.view.Window
import androidx.core.view.WindowCompat
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import app.writiq.engine.Category

// Material colour schemes built from the shared Writiq tokens (Tokens.kt is generated from
// packages/design/tokens.mjs): graphite and white chrome, brand green for what Writiq offers.
private fun scheme(t: WritiqColors, dark: Boolean) = if (dark) {
    darkColorScheme(
        primary = t.brand, onPrimary = t.onBrand, primaryContainer = t.brandWash, onPrimaryContainer = t.brandText,
        secondary = t.brandText, onSecondary = t.onBrand,
        background = t.bg, onBackground = t.ink, surface = t.surface, onSurface = t.ink,
        surfaceVariant = t.surface2, onSurfaceVariant = t.ink2, surfaceContainer = t.surface2,
        surfaceContainerHigh = t.raised, outline = t.lineStrong, outlineVariant = t.line, error = t.danger,
    )
} else {
    lightColorScheme(
        primary = t.brand, onPrimary = t.onBrand, primaryContainer = t.brandWash, onPrimaryContainer = t.brandText,
        secondary = t.brandText, onSecondary = t.onBrand,
        background = t.bg, onBackground = t.ink, surface = t.surface, onSurface = t.ink,
        surfaceVariant = t.surface2, onSurfaceVariant = t.ink2, surfaceContainer = t.surface2,
        surfaceContainerHigh = t.raised, outline = t.lineStrong, outlineVariant = t.line, error = t.danger,
    )
}

/** Advice colours, one per category (the same four as the extension and desktop). */
object Pencils {
    fun color(c: Category, dark: Boolean): Color {
        val t = if (dark) Tokens.Dark else Tokens.Light
        return when (c) {
            Category.Correctness -> t.correctness
            Category.Clarity -> t.clarity
            Category.Style -> t.style
            Category.Audience -> t.audience
        }
    }

    fun wash(c: Category, dark: Boolean): Color {
        val t = if (dark) Tokens.Dark else Tokens.Light
        return when (c) {
            Category.Correctness -> t.correctnessWash
            Category.Clarity -> t.clarityWash
            Category.Style -> t.styleWash
            Category.Audience -> t.audienceWash
        }
    }
}

/** Confirmation colour: brand-green text that meets contrast on the current surface. */
val Ok: Color
    @Composable @ReadOnlyComposable
    get() = if (isSystemInDarkTheme()) Tokens.Dark.brandText else Tokens.Light.brandText

@Composable
fun WritiqTheme(window: Window, darkHeader: Boolean = false, content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val colors = scheme(if (dark) Tokens.Dark else Tokens.Light, dark)
    SideEffect {
        WindowCompat.getInsetsController(window, window.decorView).apply {
            isAppearanceLightStatusBars = !dark && !darkHeader
            isAppearanceLightNavigationBars = !dark
        }
        if (Build.VERSION.SDK_INT >= 29) window.isNavigationBarContrastEnforced = false
    }
    MaterialTheme(colorScheme = colors) {
        CompositionLocalProvider(LocalContentColor provides colors.onBackground, content = content)
    }
}
