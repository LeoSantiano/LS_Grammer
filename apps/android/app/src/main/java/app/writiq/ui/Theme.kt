package app.writiq.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import app.writiq.engine.Category

// Indigo ink and marigold, with the proofreader's coloured pencils for suggestion categories.
private val Light = lightColorScheme(
    primary = Color(0xFF2E3592),
    onPrimary = Color.White,
    secondary = Color(0xFFC07408),
    background = Color(0xFFE7E9F0),
    surface = Color.White,
    onSurface = Color(0xFF1B1E33),
    onSurfaceVariant = Color(0xFF4A4F6A),
    outline = Color(0xFFDFE2EC),
)

private val Dark = darkColorScheme(
    primary = Color(0xFFA9B0FF),
    onPrimary = Color(0xFF11132A),
    secondary = Color(0xFFF2A32C),
    background = Color(0xFF13152A),
    surface = Color(0xFF1C1F3A),
    onSurface = Color(0xFFE8E9F5),
    onSurfaceVariant = Color(0xFFB9BCD6),
    outline = Color(0xFF2A2E52),
)

object Pencils {
    fun color(c: Category, dark: Boolean): Color = when (c) {
        Category.Correctness -> if (dark) Color(0xFFFF7A6E) else Color(0xFFD23D31)
        Category.Clarity -> if (dark) Color(0xFF4FD1C2) else Color(0xFF0B8379)
        Category.Style -> if (dark) Color(0xFFD08AE6) else Color(0xFF86399C)
        Category.Audience -> if (dark) Color(0xFFF2B055) else Color(0xFFC07408)
    }

    fun wash(c: Category, dark: Boolean): Color = color(c, dark).copy(alpha = if (dark) 0.22f else 0.14f)
}

val Ok = Color(0xFF1F7A46)

@Composable
fun WritiqTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light, content = content)
}
