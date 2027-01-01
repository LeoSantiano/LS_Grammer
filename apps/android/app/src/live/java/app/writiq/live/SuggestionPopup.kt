package app.writiq.live

import android.content.Context
import android.content.res.Configuration
import android.content.res.ColorStateList
import android.graphics.PixelFormat
import android.graphics.Rect
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.RippleDrawable
import android.os.Build
import android.text.TextUtils
import android.view.Gravity
import android.view.View
import android.view.WindowManager
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.compose.ui.graphics.toArgb
import app.writiq.engine.Issue
import app.writiq.ui.Tokens
import kotlin.math.roundToInt

/** A small, non-focusable window that leaves the editor and keyboard active. */
internal class SuggestionPopup(private val context: Context) {
    private val manager = context.getSystemService(WindowManager::class.java)
    private var view: View? = null
    private var content: Pair<Int, Issue?>? = null
    private var placement: Rect? = null
    private val colors get() = if (context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK ==
        Configuration.UI_MODE_NIGHT_YES) Tokens.Dark else Tokens.Light

    fun show(
        available: Rect,
        anchor: Rect,
        count: Int,
        issue: Issue?,
        onToggle: () -> Unit,
        onDismiss: () -> Unit,
        onBlockApp: () -> Unit,
        onApply: () -> Unit,
    ) {
        val margin = dp(12)
        val top = maxOf(available.top + margin, dp(32))
        val bottom = available.bottom - margin
        val width = minOf(dp(if (issue == null) 184 else 344), available.width() - 2 * margin)
        val maxHeight = bottom - top
        if (width < dp(144) || maxHeight < dp(48)) return hide()
        val key = count to issue
        if (content != key) hide()
        val existing = view
        val panel = existing ?: if (issue == null) {
            action(if (count == 1) "Writiq · 1 suggestion" else "Writiq · $count suggestions", true, onToggle)
        } else {
            review(count, issue, onToggle, onDismiss, onBlockApp, onApply)
        }

        panel.measure(
            View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY),
            View.MeasureSpec.makeMeasureSpec(maxHeight, View.MeasureSpec.AT_MOST),
        )
        val height = panel.measuredHeight
        val left = (anchor.right - width).coerceIn(available.left + margin, available.right - width - margin)
        val above = anchor.top - margin - height
        val below = anchor.bottom + margin
        val y = when {
            above >= top -> above
            below + height <= bottom -> below
            else -> top
        }
        val rect = Rect(left, y, left + width, y + height)
        if (existing != null && placement == rect) return

        val params = WindowManager.LayoutParams(
            width, height, WindowManager.LayoutParams.TYPE_ACCESSIBILITY_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT,
        ).apply {
            gravity = Gravity.TOP or Gravity.LEFT
            x = rect.left
            this.y = rect.top
            title = "Writiq live suggestions"
            if (Build.VERSION.SDK_INT >= 30) setFitInsetsTypes(0)
        }
        try {
            if (existing == null) manager.addView(panel, params) else manager.updateViewLayout(panel, params)
            view = panel
            content = key
            placement = rect
        } catch (_: WindowManager.BadTokenException) {
            hide()
        }
    }

    private fun review(count: Int, issue: Issue, onToggle: () -> Unit, onDismiss: () -> Unit, onBlockApp: () -> Unit, onApply: () -> Unit): View {
        val palette = colors
        val header = LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(label("Writiq · $count ${if (count == 1) "suggestion" else "suggestions"}", 13, palette.brandText.toArgb(), true),
                LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f))
            addView(action("Close", false, onToggle))
        }
        val actions = LinearLayout(context).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(action("Off in this app", false, onBlockApp))
            addView(View(context), LinearLayout.LayoutParams(0, 1, 1f))
            addView(action("Skip", false, onDismiss))
            addView(action("Apply", true, onApply))
        }
        val replacement = issue.replacements.first()
        val preview = when {
            replacement.isBlank() -> "Remove “${issue.original.trim()}”"
            issue.original.isBlank() -> "Insert “${replacement.trim()}”"
            else -> "${issue.original.trim()} → ${replacement.trim()}"
        }
        val body = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), dp(4), dp(14), dp(8))
            addView(header)
            addView(label(issue.title, 16, palette.ink.toArgb(), true))
            addView(label(preview, 16, palette.brandText.toArgb(), true).apply {
                setPadding(0, dp(6), 0, dp(6))
            })
            if (issue.message.isNotBlank() && issue.message != issue.title) {
                addView(label(issue.message, 14, palette.ink2.toArgb()))
            }
            addView(actions)
        }
        return ScrollView(context).apply {
            background = shape(palette.surface.toArgb(), 18, palette.lineStrong.toArgb())
            clipToOutline = true
            addView(body)
        }
    }

    private fun label(value: String, size: Int, color: Int, bold: Boolean = false) = TextView(context).apply {
        text = value
        textSize = size.toFloat()
        setTextColor(color)
        if (bold) setTypeface(typeface, Typeface.BOLD)
        maxLines = 3
        ellipsize = TextUtils.TruncateAt.END
    }

    private fun action(value: String, primary: Boolean, click: () -> Unit) = Button(context).apply {
        val palette = colors
        val foreground = if (primary) palette.onBrand else palette.brandText
        val fill = if (primary) palette.brand.toArgb() else android.graphics.Color.TRANSPARENT
        backgroundTintList = null
        stateListAnimator = null
        background = RippleDrawable(
            ColorStateList.valueOf(foreground.copy(alpha = 0.18f).toArgb()),
            shape(fill, 24), shape(android.graphics.Color.WHITE, 24),
        )
        isAllCaps = false
        minHeight = dp(48)
        minimumHeight = dp(48)
        minWidth = 0
        minimumWidth = 0
        maxLines = 2
        text = value
        textSize = 14f
        setTextColor(foreground.toArgb())
        setPadding(dp(10), 0, dp(10), 0)
        setOnClickListener { click() }
    }

    private fun shape(fill: Int, radius: Int, border: Int? = null) = GradientDrawable().apply {
        setColor(fill)
        cornerRadius = dp(radius).toFloat()
        if (border != null) setStroke(dp(1), border)
    }

    fun hide() {
        view?.let { manager.removeViewImmediate(it) }
        view = null
        content = null
        placement = null
    }

    private fun dp(value: Int) = (context.resources.displayMetrics.density * value).roundToInt()
}
