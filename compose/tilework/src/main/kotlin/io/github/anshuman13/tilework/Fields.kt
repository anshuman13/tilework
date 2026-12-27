package io.github.anshuman13.tilework

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.CheckboxDefaults
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.SwitchColors
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.error
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import io.github.anshuman13.tilework.colors.TileworkColors
import androidx.compose.material3.Checkbox as M3Checkbox
import androidx.compose.material3.Switch as M3Switch

private const val CHOICE_SM_SCALE = 0.8f
private const val HALF = 0.5f
private const val DISABLED_ALPHA = 0.5f
private const val DISABLED_TRACK_ALPHA = 0.38f

private const val CARET_BAND = 120f

/**
 * A box to type in; give it a label, and an error when the value is wrong.
 *
 * @param value The text in the box.
 * @param onValueChange Gets the text after every change.
 * @param singleLine Keeps the text on one line, and Enter does not add one.
 * @param minLines The least height, in lines of text.
 * @param maxLines The greatest height; longer text scrolls.
 * @param keyboardOptions The kind of keyboard; `KeyboardType.Password` also hides the text.
 * @param keyboardActions What the action key of the keyboard does.
 * @param leading Stands before the text, such as an icon.
 * @param trailing Stands after the text, such as an [IconBtn].
 * @param pill Fully round ends, for a box that stands alone.
 * @param style The style of the text.
 * @param size How tall the box is.
 * @sample io.github.anshuman13.tilework.samples.TextFieldSample
 */
@Composable
public fun TextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    singleLine: Boolean = false,
    minLines: Int = 1,
    maxLines: Int = if (singleLine) 1 else Int.MAX_VALUE,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
    pill: Boolean = false,
    style: TextStyle = Type.body,
    enabled: Boolean = true,
    label: String? = null,
    hint: String? = null,
    error: String? = null,
    size: FieldSize = FieldSize.Md,
) {
    if (label != null) {
        FieldColumn(label, hint, error, modifier, enabled, readLabel = false) {
            TextField(
                value, onValueChange, Modifier, placeholder, singleLine, minLines, maxLines, keyboardOptions,
                keyboardActions, leading, trailing, pill, style, enabled, size, invalid = error != null, label
            )
        }
        return
    }
    TextField(
        value, onValueChange, if (enabled) modifier else modifier.alpha(DISABLED_ALPHA), placeholder, singleLine,
        minLines, maxLines, keyboardOptions, keyboardActions, leading, trailing, pill, style, enabled, size,
        invalid = error != null, hint = hint, error = error
    )
}

@Composable
private fun TextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier,
    placeholder: String,
    singleLine: Boolean,
    minLines: Int,
    maxLines: Int,
    keyboardOptions: KeyboardOptions,
    keyboardActions: KeyboardActions,
    leading: (@Composable () -> Unit)?,
    trailing: (@Composable () -> Unit)?,
    pill: Boolean,
    style: TextStyle,
    enabled: Boolean,
    size: FieldSize,
    invalid: Boolean,
    label: String? = null,
    hint: String? = null,
    error: String? = null,
) {
    val c = palette
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val bring = remember { BringIntoViewRequester() }
    // The field keeps its own caret so a multi-line field can bring the caret line into view while typing, above the
    // keyboard.
    var held by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    val shown = if (held.text == value) held else TextFieldValue(value, TextRange(value.length))
    var layout by remember { mutableStateOf<TextLayoutResult?>(null) }
    CaretInView(bring, shown, layout, focused && !singleLine)
    BasicTextField(
        shown, {
            held = it
            if (it.text != value) onValueChange(it.text)
        },
        modifier.fillMaxWidth().bringIntoViewRequester(bring),
        visualTransformation = if (keyboardOptions.keyboardType == KeyboardType.Password) {
            PasswordVisualTransformation()
        } else {
            VisualTransformation.None
        },
        onTextLayout = { layout = it },
        enabled = enabled,
        textStyle = style.copy(color = c.fg),
        cursorBrush = SolidColor(c.accent),
        singleLine = singleLine, minLines = minLines, maxLines = maxLines,
        keyboardOptions = keyboardOptions, keyboardActions = keyboardActions,
        interactionSource = interaction,
        decorationBox = { inner ->
            // The note is inside the field, so the field keeps its place and the focus when one comes or goes.
            Column(verticalArrangement = Arrangement.spacedBy(Tokens.sp2)) {
                FieldFrame(
                    value.isEmpty(), focused, placeholder, singleLine, pill, style, leading, trailing, inner, size,
                    invalid, label
                )
                FieldNote(hint, error)
            }
        },
    )
}

// Brings the line of the caret into view while typing in a field of more lines, above the keyboard.
@Composable
private fun CaretInView(
    bring: BringIntoViewRequester,
    value: TextFieldValue,
    layout: TextLayoutResult?,
    typing: Boolean
) = LaunchedEffect(value.selection, layout, typing) {
    val l = layout ?: return@LaunchedEffect
    if (!typing || l.layoutInput.text.length != value.text.length) return@LaunchedEffect
    bring.bringIntoView(l.getCursorRect(value.selection.end).inflate(CARET_BAND))
}

/**
 * Text that is changed where it stands on a page, without a box around it: a title or a note.
 *
 * @param value The text.
 * @param onValueChange Gets the text after every change.
 * @param label What the text is. TalkBack reads it; it does not show.
 * @param placeholder Shows while the field is empty.
 * @param style The size and weight of the text.
 * @param singleLine Keeps the text on one line.
 * @param keyboardOptions Which keyboard opens, and its action key.
 * @param keyboardActions What the action key does.
 * @param maxLines The greatest height; longer text scrolls.
 * @param onCaret Gets the place of the caret after every change, for a menu that follows what is typed.
 * @param inset The room above and below the text.
 * @param color The colour of the text; null for the usual one.
 * @sample io.github.anshuman13.tilework.samples.InlineFieldSample
 */
@Composable
public fun InlineField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    style: TextStyle = Type.body,
    singleLine: Boolean = false,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    maxLines: Int = if (singleLine) 1 else Int.MAX_VALUE,
    onCaret: (Int) -> Unit = {},
    inset: Dp = Tokens.sp6,
    color: Color? = null
) {
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    val bring = remember { BringIntoViewRequester() }
    var held by remember { mutableStateOf(TextFieldValue(value, TextRange(value.length))) }
    val shown = if (held.text == value) held else TextFieldValue(value, TextRange(value.length))
    var layout by remember { mutableStateOf<TextLayoutResult?>(null) }
    CaretInView(bring, shown, layout, focused && !singleLine)
    BasicTextField(
        shown,
        {
            held = it
            if (it.text != value) onValueChange(it.text)
            onCaret(it.selection.end)
        },
        modifier.fillMaxWidth().heightIn(min = Tokens.touch).bringIntoViewRequester(bring),
        onTextLayout = { layout = it },
        textStyle = style.copy(color = color ?: palette.fg),
        cursorBrush = SolidColor(palette.accent),
        singleLine = singleLine,
        maxLines = maxLines,
        keyboardOptions = keyboardOptions,
        keyboardActions = keyboardActions,
        interactionSource = interaction,
        decorationBox = { inner ->
            Box(Modifier.readAs(label).padding(vertical = inset), contentAlignment = Alignment.CenterStart) {
                val quiet = themeShape.inlineField.placeholderInk(palette)
                if (value.isEmpty()) Text(placeholder, style = style, color = quiet)
                inner()
            }
        }
    )
}

/**
 * A text field whose caret and selection the caller holds, for inserting text at the caret.
 *
 * @param value The text with its caret and selection.
 * @param onValueChange Gets the text and caret after every change.
 * @param minLines The least height, in lines of text.
 * @param singleLine Keeps the text on one line.
 * @sample io.github.anshuman13.tilework.samples.TextFieldCaretSample
 */
@Composable
public fun TextField(
    value: TextFieldValue,
    onValueChange: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    minLines: Int = 1,
    singleLine: Boolean = false
) {
    NamedField(value, onValueChange, null, modifier, placeholder, minLines, singleLine)
}

// [name] is only read, for a field whose name shows somewhere else.
@Composable
internal fun NamedField(
    value: TextFieldValue,
    onValueChange: (TextFieldValue) -> Unit,
    name: String?,
    modifier: Modifier = Modifier,
    placeholder: String = "",
    minLines: Int = 1,
    singleLine: Boolean = false
) {
    val c = palette
    val interaction = remember { MutableInteractionSource() }
    val focused by interaction.collectIsFocusedAsState()
    BasicTextField(
        value, onValueChange,
        modifier.fillMaxWidth(),
        textStyle = Type.body.copy(color = c.fg),
        cursorBrush = SolidColor(c.accent),
        singleLine = singleLine, minLines = minLines,
        interactionSource = interaction,
        decorationBox = { inner ->
            FieldFrame(
                value.text.isEmpty(), focused, placeholder, singleLine, false, Type.body, null, null, inner,
                label = name
            )
        },
    )
}

// The label stands above the box; this makes TalkBack read it together with the field.
private fun Modifier.readAs(label: String?) =
    if (label == null) this else semantics { text = AnnotatedString(label) }

@Composable
private fun FieldFrame(
    empty: Boolean,
    focused: Boolean,
    placeholder: String,
    singleLine: Boolean,
    pill: Boolean,
    style: TextStyle,
    leading: (@Composable () -> Unit)?,
    trailing: (@Composable () -> Unit)?,
    inner: @Composable () -> Unit,
    size: FieldSize = FieldSize.Md,
    invalid: Boolean = false,
    label: String? = null,
) {
    val c = palette
    val shape = RoundedCornerShape(if (pill) size.height / 2 else Tokens.radius)
    val side = if (pill) Tokens.sp8 else Tokens.sp6
    val raised = LocalRaisedField.current
    val edge = fieldBorder(focused, invalid, c)
    Row(
        Modifier.readAs(label).fillMaxWidth().heightIn(
            min = size.height
        ).clip(shape).background(if (raised) c.raised else c.sunken)
            .border(Tokens.hairline, if (raised && !focused) c.borderCard else edge, shape)
            .padding(
                start = side,
                end = if (trailing != null) Tokens.gapXs else side
            ),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4),
    ) {
        ContentColor(c.fgMuted) { leading?.invoke() }
        Box(Modifier.weight(1f).padding(vertical = Tokens.sp4)) {
            if (empty && placeholder.isNotEmpty()) {
                Text(
                    placeholder,
                    style = style,
                    color = c.fgMuted,
                    maxLines = if (singleLine) 1 else Int.MAX_VALUE,
                    overflow = TextOverflow.Ellipsis
                )
            }
            inner()
        }
        ContentColor(c.fgMuted) { trailing?.invoke() }
    }
}

/**
 * The search box above a list, with a clear button once there is text.
 *
 * @param value The text in the box.
 * @param onValueChange Gets the text after every change.
 * @param placeholder What is searched, such as "Search notes".
 * @param focus Puts the cursor in it when it opens empty, for a page that is there to search.
 * @param raised Lifts it off the page with a light fill and an edge, for a long list.
 * @param filtered Shows the filter button as on.
 * @param icon The name of the icon before the text, when it searches something else than the list under it.
 * @param onFilter Adds a filter button beside it, and runs after a tap on that.
 * @sample io.github.anshuman13.tilework.samples.SearchFieldSample
 */
@Composable
public fun SearchField(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    modifier: Modifier = Modifier,
    focus: Boolean = false,
    raised: Boolean = false,
    filtered: Boolean = false,
    icon: String = "search",
    onFilter: (() -> Unit)? = null
) {
    val asks = remember { FocusRequester() }
    if (focus) LaunchedEffect(Unit) { if (value.isEmpty()) asks.requestFocus() }
    val box: @Composable (Modifier) -> Unit = {
        CompositionLocalProvider(LocalRaisedField provides raised) {
            SearchBox(value, onValueChange, placeholder, icon, it.focusRequester(asks))
        }
    }
    if (onFilter == null) return box(modifier)
    Row(modifier.padding(end = Tokens.sp4), verticalAlignment = Alignment.CenterVertically) {
        box(Modifier.weight(1f))
        IconBtn("list-filter", LocalStrings.current.filter, onFilter, on = filtered)
    }
}

private val LocalRaisedField = staticCompositionLocalOf { false }

@Composable
private fun SearchBox(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    icon: String,
    modifier: Modifier
) {
    TextField(
        value,
        onValueChange,
        // The placeholder is the name of the field, also when it no longer shows.
        modifier.padding(horizontal = Tokens.listPad, vertical = Tokens.sp4)
            .then(if (value.isEmpty()) Modifier else Modifier.semantics { contentDescription = placeholder }),
        placeholder = placeholder,
        singleLine = true,
        pill = true,
        leading = { TileworkIcon(icon, tint = if (icon == "search") LocalContentColor.current else palette.fg) },
        trailing = if (value.isNotEmpty()) {
            { IconBtn("close", LocalStrings.current.clear, { onValueChange("") }) }
        } else {
            null
        },
    )
}

/**
 * The small label above a control that has no label of its own.
 *
 * @sample io.github.anshuman13.tilework.samples.FieldLabelSample
 */
@Composable
public fun FieldLabel(text: String, modifier: Modifier = Modifier): Unit =
    Text(text, modifier, style = Type.label, color = palette.fgMuted)

/** How tall a text field is; keep [Md] unless the field sits in a dense row or stands alone. */
public enum class FieldSize(internal val height: Dp) { Sm(Tokens.controlMd), Md(Tokens.touch), Lg(Tokens.buttonLg) }

/** How large a checkbox or switch is drawn; the row stays 48dp high with [Sm] too. */
public enum class ChoiceSize(internal val scale: Float) { Sm(CHOICE_SM_SCALE), Md(1f) }

internal fun fieldBorder(focused: Boolean, invalid: Boolean, c: TileworkColors): Color = when {
    invalid -> c.err
    focused -> c.fg
    else -> Color.Transparent
}

// Label above, the control, then the error in err or else one hint line, sp2 apart. Without [readLabel] TalkBack skips
// the label, because the control says it itself.
@Composable
internal fun FieldColumn(
    label: String?,
    hint: String?,
    error: String?,
    modifier: Modifier,
    enabled: Boolean,
    readLabel: Boolean = true,
    content: @Composable () -> Unit
) {
    Column(
        modifier.fillMaxWidth().alpha(if (enabled) 1f else DISABLED_ALPHA),
        verticalArrangement = Arrangement.spacedBy(Tokens.sp2)
    ) {
        if (label != null) FieldLabel(label, if (readLabel) Modifier else Modifier.clearAndSetSemantics {})
        content()
        FieldNote(hint, error)
    }
}

@Composable
private fun FieldNote(hint: String?, error: String?) {
    when {
        error != null -> Text(error, Modifier.semantics { error(error) }, style = Type.caption, color = palette.err)
        hint != null -> Text(hint, style = Type.caption, color = palette.fgMuted)
    }
}

/**
 * A yes or no that is saved with a form, or one of several picks; the whole row toggles.
 *
 * @param checked Whether it is on.
 * @param onCheckedChange Gets the new value after a tap.
 * @param size How large it is drawn; the row stays 48dp high.
 * @sample io.github.anshuman13.tilework.samples.CheckboxSample
 */
@Composable
public fun Checkbox(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    error: String? = null,
    size: ChoiceSize = ChoiceSize.Md,
    enabled: Boolean = true,
): Unit = ChoiceLine(
    label,
    hint,
    error,
    size,
    enabled,
    modifier,
    Modifier.toggleable(checked, enabled = enabled, role = Role.Checkbox, onValueChange = onCheckedChange),
    trailing = false
) { TickMark(checked, enabled = enabled) }

/**
 * Only the box of a [Checkbox], for a row of your own that takes the tap.
 *
 * @param on Whether it is ticked.
 * @sample io.github.anshuman13.tilework.samples.TickMarkSample
 */
@Composable
public fun TickMark(on: Boolean, modifier: Modifier = Modifier, enabled: Boolean = true): Unit = M3Checkbox(
    on,
    null,
    modifier,
    enabled = enabled,
    colors = CheckboxDefaults.colors(
        checkedColor = palette.primary,
        uncheckedColor = palette.borderStrong,
        checkmarkColor = palette.onPrimary,
        disabledCheckedColor = palette.primary,
        disabledUncheckedColor = palette.borderStrong
    )
)

/**
 * An on or off that applies at once; the whole row toggles.
 *
 * @param checked Whether it is on.
 * @param onCheckedChange Gets the new value after a tap.
 * @param size How large it is drawn; the row stays 48dp high.
 * @sample io.github.anshuman13.tilework.samples.SwitchSample
 */
@Composable
public fun Switch(
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
    label: String,
    modifier: Modifier = Modifier,
    hint: String? = null,
    size: ChoiceSize = ChoiceSize.Md,
    enabled: Boolean = true,
): Unit = ChoiceLine(
    label,
    hint,
    null,
    size,
    enabled,
    modifier,
    Modifier.toggleable(checked, enabled = enabled, role = Role.Switch, onValueChange = onCheckedChange),
    trailing = true
) { SwitchMark(checked, enabled) }

// The switch by itself, in a row that is the control.
@Composable
internal fun SwitchMark(on: Boolean, enabled: Boolean = true) =
    M3Switch(on, null, enabled = enabled, colors = switchColors(faded = true))

// Filled with the same colour as the main button when it is on.
// [faded] is for a row that is faded as a whole when it is off.
@Composable
internal fun switchColors(faded: Boolean = false): SwitchColors {
    val off = if (faded) 1f else DISABLED_TRACK_ALPHA
    return SwitchDefaults.colors(
        checkedThumbColor = palette.onPrimary,
        checkedTrackColor = palette.primary,
        disabledCheckedThumbColor = palette.onPrimary,
        disabledCheckedTrackColor = palette.primary.copy(alpha = off),
        disabledUncheckedThumbColor = palette.borderStrong.copy(alpha = off),
        disabledUncheckedTrackColor = palette.sunken.copy(alpha = off),
        disabledUncheckedBorderColor = palette.borderStrong.copy(alpha = off)
    )
}

@Composable
internal fun ChoiceLine(
    label: String,
    hint: String?,
    error: String?,
    size: ChoiceSize,
    enabled: Boolean,
    modifier: Modifier,
    action: Modifier,
    trailing: Boolean,
    control: @Composable () -> Unit
) {
    val style = if (size == ChoiceSize.Sm) Type.meta else Type.body
    val line = with(LocalDensity.current) { style.lineHeight.toDp() }
    // The control stands beside the first line of the label, and the note right under the label.
    val band = maxOf(Tokens.touch, line + Tokens.sp4 * 2)
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    // A small switch keeps its end on the margin.
    val origin = if (!trailing) TransformOrigin.Center else TransformOrigin(if (rtl) 0f else 1f, HALF)
    val shrink = Modifier.height(band).graphicsLayer {
        scaleX = size.scale
        scaleY = size.scale
        transformOrigin = origin
    }
    Row(
        modifier.fillMaxWidth().alpha(if (enabled) 1f else DISABLED_ALPHA).then(action),
        horizontalArrangement = Arrangement.spacedBy(Tokens.sp4)
    ) {
        if (!trailing) Box(shrink, Alignment.Center) { control() }
        Column(Modifier.weight(1f).padding(bottom = Tokens.sp4)) {
            Text(label, Modifier.firstLineIn(band), style = style, color = palette.fg)
            FieldNote(hint, error)
        }
        if (trailing) Box(shrink, Alignment.Center) { control() }
    }
}
