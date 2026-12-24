package io.github.oscarbc96.lola.pairing

import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner

/** The frame of every screen of this package. */
@Composable
internal fun LinkPage(
    title: String,
    help: String?,
    modifier: Modifier = Modifier,
    banner: String? = null,
    action: (@Composable () -> Unit)? = null,
    content: @Composable ColumnScope.() -> Unit,
) {
    Scaffold(modifier) { padding ->
        Column(
            Modifier
                .fillMaxSize()
                .padding(padding)
                .imePadding()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 20.dp, vertical = 16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            banner?.let { ConnectionBanner(it) }
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    title,
                    Modifier.weight(1f).semantics { heading() },
                    fontSize = 32.sp,
                    lineHeight = 36.sp,
                    fontWeight = FontWeight.Bold,
                )
                action?.invoke()
            }
            help?.let { Text(it, fontSize = 17.sp, lineHeight = 23.sp) }
            content()
        }
    }
}

@Composable
internal fun BigButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    quiet: Boolean = false,
) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.fillMaxWidth().heightIn(min = 64.dp),
        shape = RoundedCornerShape(12.dp),
        color = when {
            !enabled -> colors.disabled
            quiet -> colors.chip
            else -> colors.primary
        },
        contentColor = when {
            !enabled -> colors.onDisabled
            quiet -> colors.ink
            else -> colors.onPrimary
        },
    ) {
        Box(Modifier.padding(horizontal = 12.dp, vertical = 8.dp), contentAlignment = Alignment.Center) {
            Text(text, fontSize = 20.sp, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center)
        }
    }
}

/** What did not go well: an icon and words, never colour alone. */
@Composable
internal fun Problem(text: String, modifier: Modifier = Modifier) {
    val colors = LolaThemeTokens.colors
    Surface(
        modifier = modifier.fillMaxWidth().semantics { liveRegion = LiveRegionMode.Polite },
        shape = RoundedCornerShape(12.dp),
        color = colors.dangerContainer,
        contentColor = colors.onDangerContainer,
    ) {
        Row(
            Modifier.padding(12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Warning, contentDescription = null)
            Text(text, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
        }
    }
}

/** One box per digit; the next one is green. */
@Composable
internal fun DigitCells(digits: String, count: Int, modifier: Modifier = Modifier) {
    val colors = LolaThemeTokens.colors
    Row(modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        repeat(count) { at ->
            val edge = if (at == digits.length) colors.primary else colors.onDisabled
            Surface(
                Modifier.weight(1f).height(60.dp).border(2.dp, edge, RoundedCornerShape(10.dp)),
                shape = RoundedCornerShape(10.dp),
                color = colors.surface,
                contentColor = colors.ink,
            ) {
                Box(contentAlignment = Alignment.Center) {
                    Text(
                        digits.getOrNull(at)?.toString().orEmpty(),
                        fontSize = 28.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
            }
        }
    }
}

/** How many digits of a PIN there are, without saying which. */
@Composable
internal fun PinDots(length: Int, label: String) {
    val colors = LolaThemeTokens.colors
    Row(
        Modifier
            .fillMaxWidth()
            .padding(vertical = 8.dp)
            .semantics { contentDescription = "$label $length" },
        horizontalArrangement = Arrangement.spacedBy(14.dp, Alignment.CenterHorizontally),
    ) {
        repeat(LONGEST_PIN) { at ->
            Surface(
                Modifier.size(18.dp).border(2.dp, colors.ink, CircleShape),
                shape = CircleShape,
                color = if (at < length) colors.ink else Color.Transparent,
                content = {},
            )
        }
    }
}

/** The key that leaves a screen of digits. */
internal class BackKey(val text: String, val onClick: () -> Unit)

/** Big keys for a code or a PIN: no system keyboard covers the screen. */
@Composable
internal fun Keypad(
    erase: String,
    enabled: Boolean,
    onDigit: (Char) -> Unit,
    onErase: () -> Unit,
    back: BackKey? = null,
) {
    val focus = LocalFocusManager.current
    val press = { digit: Char ->
        focus.clearFocus()
        onDigit(digit)
    }
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        listOf("123", "456", "789").forEach { row ->
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                row.forEach { DigitKey(it, enabled, press, Modifier.weight(1f)) }
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            if (back == null) {
                Box(Modifier.weight(1f))
            } else {
                Key(back.text, 18, enabled = true, back.onClick, Modifier.weight(1f).testTag("back"))
            }
            DigitKey('0', enabled, press, Modifier.weight(1f))
            Key(erase, 18, enabled, onErase, Modifier.weight(1f).testTag("key-erase"))
        }
    }
}

@Composable
private fun DigitKey(digit: Char, enabled: Boolean, onDigit: (Char) -> Unit, modifier: Modifier) =
    Key(digit.toString(), 28, enabled, { onDigit(digit) }, modifier.testTag("key-$digit"))

@Composable
private fun Key(text: String, size: Int, enabled: Boolean, onClick: () -> Unit, modifier: Modifier) {
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = 68.dp),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.surface,
        contentColor = LolaThemeTokens.colors.ink,
    ) {
        Box(contentAlignment = Alignment.Center) {
            Text(text, fontSize = size.sp, fontWeight = FontWeight.Bold, maxLines = 1)
        }
    }
}

/** A white card, green when it is the chosen one. */
@Composable
internal fun ChoiceCard(
    chosen: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val colors = LolaThemeTokens.colors
    Surface(
        selected = chosen,
        onClick = onClick,
        modifier = modifier,
        shape = RoundedCornerShape(14.dp),
        color = if (chosen) colors.primary else colors.surface,
        contentColor = if (chosen) colors.onPrimary else colors.ink,
        content = content,
    )
}

/** A short word in a corner of a card. */
@Composable
internal fun Tag(text: String) {
    Surface(shape = RoundedCornerShape(8.dp), color = LolaThemeTokens.colors.amber, contentColor = LolaLight.ink) {
        Text(
            text,
            Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
            fontSize = 14.sp,
            fontWeight = FontWeight.Bold,
        )
    }
}
