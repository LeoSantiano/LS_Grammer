package app.writiq.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.OffsetMapping
import androidx.compose.ui.text.input.TransformedText
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.writiq.R
import app.writiq.engine.Category
import app.writiq.engine.Issue

/**
 * The page. Suggestions are underlined in their category's pencil colour; the one being read is
 * also washed with that colour so the eye can find it.
 */
@Composable
fun WritingSurface(
    state: EditorState,
    placeholder: String,
    modifier: Modifier = Modifier,
    textStyle: TextStyle = EditorText,
) {
    val dark = isSystemInDarkTheme()
    val colors = MaterialTheme.colorScheme
    val issues = state.issues
    val activeKey = state.activeKey
    val active = issues.firstOrNull { it.key == activeKey }
    val transformation = remember(active, dark) {
        if (active == null) {
            VisualTransformation.None
        } else {
            VisualTransformation { text ->
                val b = AnnotatedString.Builder(text)
                if (active.start < active.end && active.end <= text.length) {
                    b.addStyle(SpanStyle(background = Pencils.color(active.category, dark).copy(alpha = if (dark) 0.30f else 0.18f)), active.start, active.end)
                }
                TransformedText(b.toAnnotatedString(), OffsetMapping.Identity)
            }
        }
    }
    BasicTextField(
        value = state.value,
        onValueChange = state::onValueChange,
        textStyle = textStyle.copy(color = colors.onSurface),
        cursorBrush = SolidColor(colors.primary),
        visualTransformation = transformation,
        onTextLayout = { state.layout = it },
        modifier = modifier,
        decorationBox = { inner ->
            Box(Modifier.drawBehind { state.layout?.let { drawUnderlines(it, issues, activeKey, dark) } }) {
                if (state.text.isEmpty()) {
                    Text(placeholder, style = textStyle, color = colors.onSurfaceVariant.copy(alpha = 0.65f))
                }
                inner()
            }
        },
    )
}

private fun DrawScope.drawUnderlines(l: TextLayoutResult, issues: List<Issue>, activeKey: String?, dark: Boolean) {
    val len = l.layoutInput.text.length
    val thin = 1.7.dp.toPx()
    val thick = 2.8.dp.toPx()
    val gap = 3.dp.toPx()
    for (i in issues) {
        if (i.start >= i.end || i.end > len) continue
        val color = Pencils.color(i.category, dark)
        val first = l.getLineForOffset(i.start)
        val last = l.getLineForOffset(i.end - 1)
        for (line in first..last) {
            val left = if (line == first) l.getBoundingBox(i.start).left else l.getLineLeft(line)
            val right = if (line == last) l.getBoundingBox(i.end - 1).right else l.getLineRight(line)
            if (right <= left) continue
            val y = l.getLineBaseline(line) + gap
            drawLine(color, Offset(left, y), Offset(right, y), strokeWidth = if (i.key == activeKey) thick else thin, cap = StrokeCap.Round)
        }
    }
}

/** The suggestion being read, with its fixes as buttons. */
@Composable
fun IssueCard(state: EditorState, issue: Issue, modifier: Modifier = Modifier) {
    val dark = isSystemInDarkTheme()
    val colors = MaterialTheme.colorScheme
    val pencil = Pencils.color(issue.category, dark)
    var why by remember(issue.key) { mutableStateOf(false) }
    Surface(modifier = modifier.fillMaxWidth(), shape = RoundedCornerShape(18.dp), color = colors.surface, shadowElevation = 6.dp) {
        Column(Modifier.padding(start = 18.dp, end = 6.dp, top = 4.dp, bottom = 10.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(9.dp).background(pencil, CircleShape))
                Spacer(Modifier.width(8.dp))
                Text(issue.category.label, style = MaterialTheme.typography.labelLarge, color = pencil)
                Spacer(Modifier.weight(1f))
                IconButton(onClick = { state.next(-1) }) { Icon(painterResource(R.drawable.ic_prev), contentDescription = "Previous suggestion") }
                IconButton(onClick = { state.next(1) }) { Icon(painterResource(R.drawable.ic_next), contentDescription = "Next suggestion") }
                IconButton(onClick = { state.select(null) }) { Icon(painterResource(R.drawable.ic_close), contentDescription = "Close suggestion") }
            }
            Column(Modifier.padding(end = 12.dp)) {
                Text(issue.title, style = MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.SemiBold), color = colors.onSurface)
                Spacer(Modifier.height(2.dp))
                Text(issue.message, style = MaterialTheme.typography.bodyMedium, color = colors.onSurfaceVariant)
                if (why && issue.explanation != null) {
                    Spacer(Modifier.height(6.dp))
                    Text(issue.explanation, style = MaterialTheme.typography.bodySmall, color = colors.onSurfaceVariant)
                }
            }
            if (issue.replacements.isNotEmpty()) {
                Spacer(Modifier.height(10.dp))
                Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    issue.replacements.take(4).forEachIndexed { k, r ->
                        val label = if (r.isEmpty()) "Remove “${issue.original.trim()}”" else r
                        if (k == 0) {
                            Button(onClick = { state.apply(issue, r) }) { Text(label) }
                        } else {
                            OutlinedButton(onClick = { state.apply(issue, r) }) { Text(label) }
                        }
                    }
                }
            }
            Row(Modifier.horizontalScroll(rememberScrollState())) {
                TextButton(onClick = { state.ignore(issue) }) { Text("Ignore") }
                if (issue.kind == "spelling" || issue.kind == "typo") {
                    TextButton(onClick = { state.addToDictionary(issue) }) { Text("Add to dictionary") }
                }
                if (issue.explanation != null) {
                    TextButton(onClick = { why = !why }) { Text(if (why) "Less" else "Why?") }
                }
            }
        }
    }
}

/** How the text is doing, in one glance. Tapping it walks through the suggestions. */
@Composable
fun CheckSummary(state: EditorState, modifier: Modifier = Modifier) {
    val dark = isSystemInDarkTheme()
    val colors = MaterialTheme.colorScheme
    val issues = state.issues
    val counts = issues.groupingBy { it.category }.eachCount()
    val spoken = when {
        issues.isEmpty() -> "No suggestions"
        else -> "${issues.size} ${if (issues.size == 1) "suggestion" else "suggestions"}: " + Category.entries.mapNotNull { c -> counts[c]?.let { "$it ${c.label.lowercase()}" } }.joinToString(", ") + ". Tap to review."
    }
    Row(
        modifier
            .clip(RoundedCornerShape(12.dp))
            .clickable(enabled = issues.isNotEmpty()) { state.next(1) }
            .semantics(mergeDescendants = true) { contentDescription = spoken }
            .padding(horizontal = 10.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        when {
            state.error != null -> Text("Couldn't check this text", style = MaterialTheme.typography.labelLarge, color = colors.error, maxLines = 1, softWrap = false)
            !state.checkedOnce -> Text("Getting ready…", style = MaterialTheme.typography.labelLarge, color = colors.onSurfaceVariant, maxLines = 1, softWrap = false)
            issues.isEmpty() -> {
                Icon(painterResource(R.drawable.ic_check), contentDescription = null, tint = Ok, modifier = Modifier.size(18.dp))
                Spacer(Modifier.width(6.dp))
                Text("Looks good", style = MaterialTheme.typography.labelLarge, color = colors.onSurface, maxLines = 1, softWrap = false)
            }
            else -> {
                // One dot per kind of advice present; the spoken description carries the breakdown.
                Category.entries.filter { it in counts }.forEach { c ->
                    Box(Modifier.size(9.dp).background(Pencils.color(c, dark), CircleShape))
                    Spacer(Modifier.width(4.dp))
                }
                Spacer(Modifier.width(4.dp))
                Text(
                    "${issues.size} ${if (issues.size == 1) "suggestion" else "suggestions"}",
                    style = MaterialTheme.typography.labelLarge,
                    color = colors.onSurface,
                    maxLines = 1,
                    softWrap = false,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}
