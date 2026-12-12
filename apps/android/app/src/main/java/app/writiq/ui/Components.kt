package app.writiq.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import app.writiq.R

/** Brand primary green (the darker of the two brand greens). */
val Indigo = Tokens.BrandGreen
/** Attention colour for warnings such as the fact lock (amber, the audience advice colour). */
val Marigold = Tokens.Light.audience

/** The text people write in: a readable serif with generous leading. */
val EditorText = TextStyle(fontFamily = FontFamily.Serif, fontSize = 18.sp, lineHeight = 29.sp)

val Heading = TextStyle(fontFamily = FontFamily.Serif, fontWeight = FontWeight.SemiBold)

/**
 * The approved Writiq symbol, as supplied (full colour on light, reversed on dark). `size` is
 * the height; the width follows the artwork's proportions. `container` is kept for callers that
 * used the old tile; the artwork is never placed on a coloured tile or recoloured.
 */
@Composable
fun Mark(size: Dp, modifier: Modifier = Modifier, @Suppress("UNUSED_PARAMETER") container: Color = Color.Unspecified) {
    val res = if (isSystemInDarkTheme()) R.drawable.writiq_symbol_reverse else R.drawable.writiq_symbol_color
    Image(painterResource(res), contentDescription = null, modifier = modifier.height(size).aspectRatio(384f / 248f))
}

/** The approved Writiq wordmark, as supplied. */
@Composable
fun Wordmark(height: Dp, modifier: Modifier = Modifier) {
    val res = if (isSystemInDarkTheme()) R.drawable.writiq_wordmark_reverse else R.drawable.writiq_wordmark_color
    Image(painterResource(res), contentDescription = "Writiq", modifier = modifier.height(height).aspectRatio(720f / 247f))
}

/** A panel that rises from the bottom over a dimmed screen. Tapping outside or Back closes it. */
@Composable
fun Sheet(onDismiss: () -> Unit, content: @Composable ColumnScope.() -> Unit) {
    BackHandler(onBack = onDismiss)
    Box(Modifier.fillMaxSize()) {
        Box(
            Modifier
                .fillMaxSize()
                .background(Color.Black.copy(alpha = 0.38f))
                .clickable(interactionSource = remember { MutableInteractionSource() }, indication = null, onClick = onDismiss),
        )
        Surface(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .statusBarsPadding()
                .padding(top = 40.dp)
                .widthIn(max = 640.dp)
                .fillMaxWidth(),
            shape = RoundedCornerShape(topStart = 24.dp, topEnd = 24.dp),
            color = MaterialTheme.colorScheme.surface,
            shadowElevation = 12.dp,
        ) {
            Column(Modifier.navigationBarsPadding().imePadding().padding(start = 20.dp, end = 20.dp, top = 18.dp, bottom = 12.dp), content = content)
        }
    }
}

/** A small choice that reads as text with a light outline, for tones and languages. */
@Composable
fun Choice(label: String, selected: Boolean = false, onClick: () -> Unit) {
    val colors = MaterialTheme.colorScheme
    Surface(
        onClick = onClick,
        shape = RoundedCornerShape(50),
        color = if (selected) colors.primary else colors.surface,
        contentColor = if (selected) colors.onPrimary else colors.onSurface,
        border = if (selected) null else BorderStroke(1.dp, colors.outline),
    ) {
        Text(label, style = MaterialTheme.typography.labelLarge, modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp))
    }
}

@Composable
fun SectionTitle(text: String, modifier: Modifier = Modifier) {
    Text(text, style = Heading.copy(fontSize = 19.sp), color = MaterialTheme.colorScheme.onSurface, modifier = modifier.padding(top = 22.dp, bottom = 6.dp))
}

@Composable
fun Hint(text: String, modifier: Modifier = Modifier) {
    Text(text, style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = modifier)
}
