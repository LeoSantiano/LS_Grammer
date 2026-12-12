package app.writiq.keyboard

import android.annotation.SuppressLint
import android.content.Context
import android.content.res.Configuration
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.StateListDrawable
import android.os.Handler
import android.os.Looper
import android.text.TextUtils
import android.util.Log
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.compose.ui.graphics.toArgb
import app.writiq.R
import app.writiq.ui.Tokens
import kotlin.math.roundToInt

/** What the keyboard view asks the service to do. */
interface KeyboardHost {
    fun onText(text: String)
    fun onBackspace()
    fun onSpace()
    fun onEnter()
    fun onShift()
    fun onSuggestion(index: Int)
    fun onToolbar(action: ToolbarAction)
    fun haptics(): Boolean
}

enum class ToolbarAction { FixAll, Emoji, Paste, Settings }
enum class Layer { Letters, Symbols, More, Numbers, Emoji }
enum class Shift { Off, Once, Locked }

/** One slot of the suggestion strip. */
data class Slot(val text: String, val kind: Kind) {
    enum class Kind { Literal, Best, Plain, Correction, Fix, Clip, Status }
}

/**
 * The Writiq keyboard: a suggestion strip (or the toolbar), then the keys. Built from plain
 * views so every key is a real, labelled view for TalkBack and for automated tests.
 * Colours come from the shared Writiq tokens and follow the system light/dark setting.
 */
@SuppressLint("ViewConstructor")
class KeyboardView(context: Context, private val host: KeyboardHost) : LinearLayout(context) {
    private val dark = (context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
    private val t = if (dark) Tokens.Dark else Tokens.Light
    private val cBg = t.bg.toArgb()
    private val cKey = (if (dark) t.raised else t.surface).toArgb()
    private val cKeyPressed = t.line.toArgb()
    private val cSpecial = (if (dark) t.surface2 else t.line).toArgb()
    private val cInk = t.ink.toArgb()
    private val cInk2 = t.ink2.toArgb()
    private val cBrand = t.brand.toArgb()
    private val cOnBrand = t.onBrand.toArgb()
    private val cBrandText = t.brandText.toArgb()
    private val cBrandWash = t.brandWash.toArgb()
    private val cLine = t.line.toArgb()

    var layer = Layer.Letters
        private set
    var shift = Shift.Off
        private set
    private var emailField = false
    private var enterLabel = "⏎"
    private var toolbarOpen = false

    private val strip = LinearLayout(context)
    private val slots = LinearLayout(context)
    private val toolbar = LinearLayout(context)
    private val keys = LinearLayout(context)
    private val repeat = Handler(Looper.getMainLooper())

    init {
        orientation = VERTICAL
        setBackgroundColor(cBg)
        setPadding(dp(4), 0, dp(4), dp(6))
        buildStrip()
        addView(strip, LayoutParams(LayoutParams.MATCH_PARENT, dp(46)))
        keys.orientation = VERTICAL
        addView(keys, LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT))
        renderKeys()
    }

    private fun dp(v: Int) = (v * resources.displayMetrics.density).roundToInt()

    // ---- suggestion strip and toolbar -----------------------------------------------------------
    private fun buildStrip() {
        strip.orientation = HORIZONTAL
        strip.gravity = Gravity.CENTER_VERTICAL
        val logo = ImageView(context).apply {
            setImageResource(if (dark) R.drawable.writiq_symbol_reverse else R.drawable.writiq_symbol_color)
            scaleType = ImageView.ScaleType.FIT_CENTER
            setPadding(dp(8), dp(11), dp(8), dp(11))
            contentDescription = "Writiq tools"
            background = pill(android.graphics.Color.TRANSPARENT, cKeyPressed, dp(10))
            setOnClickListener {
                feedback(this)
                setToolbarOpen(!toolbarOpen)
            }
        }
        strip.addView(logo, LayoutParams(dp(48), LayoutParams.MATCH_PARENT))
        slots.orientation = HORIZONTAL
        slots.gravity = Gravity.CENTER_VERTICAL
        strip.addView(slots, LayoutParams(0, LayoutParams.MATCH_PARENT, 1f))

        toolbar.orientation = HORIZONTAL
        toolbar.gravity = Gravity.CENTER_VERTICAL
        for ((label, action) in listOf("Fix all" to ToolbarAction.FixAll, "Emoji" to ToolbarAction.Emoji, "Paste" to ToolbarAction.Paste, "Settings" to ToolbarAction.Settings)) {
            val b = TextView(context).apply {
                text = label
                setTextColor(if (action == ToolbarAction.FixAll) cBrandText else cInk)
                setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f)
                typeface = Typeface.DEFAULT_BOLD
                gravity = Gravity.CENTER
                setPadding(dp(14), 0, dp(14), 0)
                background = pill(if (action == ToolbarAction.FixAll) cBrandWash else cKey, cKeyPressed, dp(16))
                contentDescription = label
                setOnClickListener {
                    feedback(this)
                    setToolbarOpen(false)
                    host.onToolbar(action)
                }
            }
            toolbar.addView(b, LayoutParams(LayoutParams.WRAP_CONTENT, dp(32)).apply { marginEnd = dp(8) })
        }
        val scroller = HorizontalScrollView(context).apply {
            isHorizontalScrollBarEnabled = false
            addView(toolbar)
            visibility = View.GONE
            tag = "toolbar"
        }
        strip.addView(scroller, LayoutParams(0, LayoutParams.MATCH_PARENT, 1f))
    }

    private fun setToolbarOpen(open: Boolean) {
        toolbarOpen = open
        slots.visibility = if (open) View.GONE else View.VISIBLE
        strip.findViewWithTag<View>("toolbar").visibility = if (open) View.VISIBLE else View.GONE
        reportLayout()
    }

    override fun onLayout(changed: Boolean, l: Int, t: Int, r: Int, b: Int) {
        super.onLayout(changed, l, t, r, b)
        if (changed) reportLayout()
    }

    /**
     * For automated UI tests only, and off unless turned on from a computer with
     * `adb shell setprop log.tag.WritiqKeys DEBUG`: log where each key and strip slot is on screen.
     * Android's shell `uiautomator dump` cannot see an input method's window, so the emulator test
     * finds keys this way. Logs labels and positions only, never anything typed.
     */
    private fun reportLayout() {
        if (!Log.isLoggable(LOG_TAG, Log.DEBUG)) return
        postDelayed({
            val loc = IntArray(2)
            val out = StringBuilder("layout\n")
            fun walk(v: View) {
                if (v.visibility != View.VISIBLE) return
                if (v is ViewGroup) for (i in 0 until v.childCount) walk(v.getChildAt(i))
                val d = v.contentDescription?.toString()?.takeIf { it.isNotEmpty() } ?: return
                v.getLocationOnScreen(loc)
                out.append(loc[0] + v.width / 2).append(' ').append(loc[1] + v.height / 2).append(' ').append(d.replace('\n', ' ')).append('\n')
            }
            walk(this)
            out.append("end")
            Log.d(LOG_TAG, out.toString())
        }, 80)
    }

    fun showSlots(list: List<Slot>) {
        reportLayout()
        slots.removeAllViews()
        list.forEachIndexed { i, s ->
            if (i > 0) slots.addView(View(context).apply { setBackgroundColor(cLine) }, LayoutParams(dp(1), dp(20)))
            val v = TextView(context).apply {
                text = when (s.kind) {
                    Slot.Kind.Literal -> "“${s.text}”"
                    else -> s.text
                }
                maxLines = 1
                ellipsize = TextUtils.TruncateAt.END
                gravity = Gravity.CENTER
                setTextSize(TypedValue.COMPLEX_UNIT_SP, if (s.kind == Slot.Kind.Status) 13f else 16f)
                setTextColor(
                    when (s.kind) {
                        Slot.Kind.Correction, Slot.Kind.Fix -> cBrandText
                        Slot.Kind.Status, Slot.Kind.Literal, Slot.Kind.Clip -> cInk2
                        else -> cInk
                    },
                )
                typeface = if (s.kind == Slot.Kind.Best || s.kind == Slot.Kind.Correction || s.kind == Slot.Kind.Fix) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
                if (s.kind == Slot.Kind.Correction || s.kind == Slot.Kind.Fix) {
                    background = pill(cBrandWash, cKeyPressed, dp(14))
                    setPadding(dp(10), 0, dp(10), 0)
                } else if (s.kind != Slot.Kind.Status) {
                    background = pill(android.graphics.Color.TRANSPARENT, cKeyPressed, dp(14))
                }
                contentDescription = when (s.kind) {
                    Slot.Kind.Correction -> "Correction: ${s.text}"
                    Slot.Kind.Fix -> "Suggested fix: ${s.text}"
                    Slot.Kind.Clip -> "Paste from clipboard"
                    Slot.Kind.Literal -> "Keep ${s.text}"
                    Slot.Kind.Status -> s.text
                    else -> "Suggestion: ${s.text}"
                }
                if (s.kind != Slot.Kind.Status) {
                    setOnClickListener {
                        feedback(this)
                        host.onSuggestion(i)
                    }
                }
            }
            val lp = if (s.kind == Slot.Kind.Correction || s.kind == Slot.Kind.Fix) {
                LayoutParams(0, dp(32), 1f).apply { marginStart = dp(4); marginEnd = dp(4) }
            } else {
                LayoutParams(0, LayoutParams.MATCH_PARENT, 1f)
            }
            slots.addView(v, lp)
        }
    }

    // ---- keys -----------------------------------------------------------------------------------
    fun configure(layer: Layer, email: Boolean, enter: String) {
        this.layer = layer
        emailField = email
        enterLabel = enter
        renderKeys()
    }

    fun setLayer(l: Layer) {
        layer = l
        renderKeys()
    }

    fun setShift(s: Shift) {
        if (shift == s) return
        shift = s
        if (layer == Layer.Letters) renderKeys()
    }

    private fun renderKeys() {
        reportLayout()
        keys.removeAllViews()
        when (layer) {
            Layer.Letters -> {
                row(letters("qwertyuiop"))
                row(letters("asdfghjkl"), sidePad = 0.5f)
                row(listOf(special(shiftLabel(), "Shift", 1.5f) { host.onShift() }) + letters("zxcvbnm") + listOf(backspace(1.5f)))
                bottomRow(special("?123", "Symbols", 1.5f) { setLayer(Layer.Symbols) })
            }
            Layer.Symbols -> {
                row(chars("1234567890"))
                row(chars("@#\$_&-+()/"))
                row(listOf(special("=\\<", "More symbols", 1.5f) { setLayer(Layer.More) }) + chars("*\"':;!?") + listOf(backspace(1.5f)))
                bottomRow(special("ABC", "Letters", 1.5f) { setLayer(Layer.Letters) })
            }
            Layer.More -> {
                row(chars("~`|•√π÷×¶∆"))
                row(chars("£€¥^°={}\\%"))
                row(listOf(special("?123", "Symbols", 1.5f) { setLayer(Layer.Symbols) }) + chars("©®™✓[]<>") + listOf(backspace(1.5f)))
                bottomRow(special("ABC", "Letters", 1.5f) { setLayer(Layer.Letters) })
            }
            Layer.Numbers -> {
                row(chars("123-"))
                row(chars("456."))
                row(chars("789,"))
                row(chars("*0#") + listOf(backspace(1f)))
                row(listOf(key(" ", "Space", 3f, cKey, cInk) { host.onSpace() }, enterKey(1f)))
            }
            Layer.Emoji -> {
                EMOJI.chunked(8).forEach { group -> row(group.map { e -> key(e, e, 1f, cBg, cInk, size = 24f) { host.onText(e) } }) }
                row(listOf(special("ABC", "Letters", 1.5f) { setLayer(Layer.Letters) }, key(" ", "Space", 5f, cKey, cInk) { host.onSpace() }, backspace(1.5f)))
            }
        }
    }

    private fun shiftLabel() = when (shift) {
        Shift.Off -> "⇧"
        Shift.Once -> "⬆"
        Shift.Locked -> "⇪"
    }

    private fun bottomRow(left: View) {
        val comma = if (emailField) "@" else ","
        row(
            listOf(
                left,
                key(comma, comma, 1f, cSpecial, cInk) { host.onText(comma) },
                key("English", "Space", 4.5f, cKey, cInk2, size = 13f) { host.onSpace() },
                key(".", "Full stop", 1f, cSpecial, cInk) { host.onText(".") },
                enterKey(1.5f),
            ),
        )
    }

    private fun enterKey(weight: Float) = key(enterLabel, if (enterLabel == "⏎") "Enter" else enterLabel, weight, cBrand, cOnBrand, size = if (enterLabel.length > 2) 14f else 20f) { host.onEnter() }

    private fun letters(s: String) = s.map { c ->
        val label = if (shift != Shift.Off) c.uppercaseChar().toString() else c.toString()
        key(label, label, 1f, cKey, cInk) { host.onText(label) }
    }

    private fun chars(s: String) = s.map { c -> key(c.toString(), c.toString(), 1f, cKey, cInk) { host.onText(c.toString()) } }

    private fun special(label: String, description: String, weight: Float, action: () -> Unit) =
        key(label, description, weight, cSpecial, cInk, size = if (label.length > 1) 14f else 20f, action = action)

    @SuppressLint("ClickableViewAccessibility")
    private fun backspace(weight: Float): View {
        val v = key("⌫", "Delete", weight, cSpecial, cInk, size = 20f) { host.onBackspace() }
        // Hold to keep deleting.
        val tick = object : Runnable {
            override fun run() {
                host.onBackspace()
                repeat.postDelayed(this, 60)
            }
        }
        v.setOnLongClickListener {
            repeat.post(tick)
            true
        }
        v.setOnTouchListener { _, e ->
            if (e.actionMasked == MotionEvent.ACTION_UP || e.actionMasked == MotionEvent.ACTION_CANCEL) repeat.removeCallbacks(tick)
            false
        }
        return v
    }

    private fun row(views: List<View>, sidePad: Float = 0f) {
        val r = LinearLayout(context).apply { orientation = HORIZONTAL }
        if (sidePad > 0) r.addView(Space(context), LayoutParams(0, dp(48), sidePad))
        views.forEach { v -> r.addView(v, (v.layoutParams as? LayoutParams) ?: LayoutParams(0, dp(48), 1f)) }
        if (sidePad > 0) r.addView(Space(context), LayoutParams(0, dp(48), sidePad))
        keys.addView(r, LayoutParams(LayoutParams.MATCH_PARENT, dp(52)))
    }

    private fun key(label: String, description: String, weight: Float, bg: Int, fg: Int, size: Float = 22f, action: () -> Unit): View {
        val holder = FrameLayout(context)
        val tv = TextView(context).apply {
            text = label
            gravity = Gravity.CENTER
            setTextColor(fg)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, size)
            includeFontPadding = false
            background = pill(bg, if (bg == cBrand) t.brandHover.toArgb() else cKeyPressed, dp(7))
            contentDescription = description
            elevation = if (bg == cKey && !dark) dp(1).toFloat() else 0f
            setOnClickListener {
                feedback(this)
                action()
            }
        }
        holder.addView(tv, FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT).apply {
            setMargins(dp(3), dp(4), dp(3), dp(4))
        })
        holder.layoutParams = LayoutParams(0, dp(52), weight)
        return holder
    }

    private fun feedback(v: View) {
        if (host.haptics()) v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
    }

    private fun pill(color: Int, pressed: Int, radius: Int): StateListDrawable {
        fun shape(c: Int) = GradientDrawable().apply {
            cornerRadius = radius.toFloat()
            setColor(c)
        }
        return StateListDrawable().apply {
            addState(intArrayOf(android.R.attr.state_pressed), shape(pressed))
            addState(intArrayOf(), shape(color))
        }
    }

    private class Space(context: Context) : View(context)

    companion object {
        const val LOG_TAG = "WritiqKeys"
        val EMOJI = listOf(
            "😀", "😂", "🙂", "😊", "😍", "🤔", "😅", "😢",
            "😮", "😎", "🙏", "👍", "👏", "🙌", "💪", "👋",
            "❤️", "💚", "🎉", "✨", "🔥", "✅", "⭐", "💡",
            "☕", "🌱", "📌", "📅", "⏰", "📎", "✍️", "📝",
        )
    }
}
