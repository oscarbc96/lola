package io.github.oscarbc96.lola.admin

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Presence
import io.github.oscarbc96.lola.theme.LolaThemeTokens

/** A round button of administration. */
@Composable
internal fun Pill(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    color: Color = LolaThemeTokens.colors.chip,
    content: Color = LolaThemeTokens.colors.ink,
    enabled: Boolean = true,
    icon: ImageVector? = null,
    detail: String? = null,
) {
    Button(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = 52.dp),
        colors = ButtonDefaults.buttonColors(
            containerColor = color,
            contentColor = content,
            disabledContainerColor = LolaThemeTokens.colors.disabled,
            disabledContentColor = LolaThemeTokens.colors.onDisabled,
        ),
    ) {
        icon?.let { Icon(it, contentDescription = null, Modifier.padding(end = 8.dp)) }
        Text(text, fontSize = 17.sp, fontWeight = FontWeight.Bold)
        detail?.let {
            Spacer(Modifier.weight(1f))
            Text(it, fontSize = 19.sp, fontWeight = FontWeight.Bold, maxLines = 1)
        }
    }
}

/** A chip that is on reads as on by colour and by the mark. */
@Composable
internal fun Choice(selected: Boolean, label: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    FilterChip(
        selected = selected,
        onClick = onClick,
        label = { Text(label, fontSize = 16.sp) },
        modifier = modifier.heightIn(min = 48.dp),
        leadingIcon = if (selected) {
            { Icon(Icons.Filled.Check, contentDescription = null) }
        } else {
            null
        },
        colors = FilterChipDefaults.filterChipColors(
            selectedContainerColor = LolaThemeTokens.colors.primary,
            selectedLabelColor = LolaThemeTokens.colors.onPrimary,
            selectedLeadingIconColor = LolaThemeTokens.colors.onPrimary,
        ),
    )
}

/** A field with its name on it. */
@Composable
internal fun Field(
    label: String,
    value: String,
    onChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    hint: String? = null,
    keyboard: KeyboardType = KeyboardType.Text,
    transformation: VisualTransformation = VisualTransformation.None,
    shape: Shape = OutlinedTextFieldDefaults.shape,
    icon: ImageVector? = null,
) {
    OutlinedTextField(
        value,
        onChange,
        modifier.fillMaxWidth(),
        label = { Text(label) },
        placeholder = hint?.let { { Text(it) } },
        singleLine = true,
        shape = shape,
        leadingIcon = icon?.let { { Icon(it, contentDescription = null) } },
        visualTransformation = transformation,
        keyboardOptions = KeyboardOptions(keyboardType = keyboard),
        colors = OutlinedTextFieldDefaults.colors(
            focusedContainerColor = LolaThemeTokens.colors.surface,
            unfocusedContainerColor = LolaThemeTokens.colors.surface,
            unfocusedBorderColor = LolaThemeTokens.colors.onDisabled,
        ),
    )
}

/** A white card. */
@Composable
internal fun Card(modifier: Modifier = Modifier, content: @Composable ColumnScope.() -> Unit) {
    Surface(
        modifier.fillMaxWidth(),
        RoundedCornerShape(16.dp),
        LolaThemeTokens.colors.surface,
        LolaThemeTokens.colors.ink,
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp), content = content)
    }
}

/** What is behind a dialog or a sheet; tapping it leaves. In the window of the screen, not a popup. */
@Composable
internal fun Scrim(close: String, onClose: () -> Unit, content: @Composable () -> Unit) {
    BackHandler(onBack = onClose)
    Box(Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxSize().background(Color(0x990F1714)).clickable(onClickLabel = close, onClick = onClose))
        content()
    }
}

/** The grid of allergens a section asks for. */
internal class Grid(
    val name: String,
    val start: Map<Allergen, Presence>,
    /** What the components and options of the article hold, which the grid does not change. */
    val held: List<List<AllergenLevel>>,
    val done: (Map<Allergen, Presence>) -> Unit,
)

/** What a section asks of the screen: what covers everything, and what is not saved. */
internal class AdminHost(
    val confirm: (Confirm) -> Unit,
    val grid: (Grid) -> Unit,
    /** The words of leaving without saving, or `null` when nothing would be lost. */
    val unsaved: (String?) -> Unit,
    /** Goes on at once when `text` is `null`, and asks first otherwise. */
    val leave: (text: String?, go: () -> Unit) -> Unit,
)

internal class Confirm(
    val title: String,
    val text: String,
    val yes: String,
    /** It takes something away. */
    val danger: Boolean,
    val run: () -> Unit,
)

@Composable
internal fun ConfirmDialog(confirm: Confirm, cancel: String, onClose: () -> Unit) {
    val colors = LolaThemeTokens.colors
    Scrim(cancel, onClose) {
        Box(Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
            Surface(Modifier.fillMaxWidth(), RoundedCornerShape(24.dp), colors.surface, colors.ink) {
                Column(
                    Modifier.verticalScroll(rememberScrollState()).padding(24.dp),
                    verticalArrangement = Arrangement.spacedBy(14.dp),
                ) {
                    Text(confirm.title, Modifier.semantics { heading() }, fontSize = 25.sp, fontWeight = FontWeight.Bold)
                    Text(confirm.text, fontSize = 18.sp)
                    Pill(
                        confirm.yes,
                        {
                            onClose()
                            confirm.run()
                        },
                        Modifier.fillMaxWidth().testTag("dialog-confirm"),
                        color = if (confirm.danger) colors.onDangerContainer else colors.primary,
                        content = Color.White,
                    )
                    Pill(cancel, onClose, Modifier.fillMaxWidth().testTag("dialog-cancel"))
                }
            }
        }
    }
}
