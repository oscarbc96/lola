package io.github.oscarbc96.lola.bill

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.BillView
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.waiter.Choice

/** The special orders without a price: nothing is charged before they all have one. */
@Composable
internal fun PriceStep(repository: LolaRepository, view: BillView, onPrice: (String, Long) -> Unit) {
    var typed by rememberSaveable { mutableStateOf(mapOf<String, String>()) }
    val missing = view.lines.filter { it.price == null }
    val prices = missing.map { line -> line.unit to typed[line.unit]?.let(repository::parseMoney) }
    Box(Modifier.testTag("bill-unpriced")) { Message(repository.text("bill-unpriced-title")) }
    missing.forEach { line ->
        Surface(
            Modifier.fillMaxWidth(),
            shape = RoundedCornerShape(12.dp),
            color = LolaThemeTokens.colors.surface,
        ) {
            Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(line.name, fontSize = 20.sp, fontWeight = FontWeight.Bold)
                Text(repository.text("bill-special"))
                OutlinedTextField(
                    value = typed[line.unit].orEmpty(),
                    onValueChange = { typed = typed + (line.unit to it) },
                    modifier = Modifier.fillMaxWidth().testTag("bill-price"),
                    placeholder = { Text(repository.text("special-price-example")) },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
                    singleLine = true,
                )
            }
        }
    }
    Text(repository.text("bill-unpriced-hint"))
    Choice(
        repository.text("bill-continue"),
        { prices.forEach { (unit, price) -> price?.let { onPrice(unit, it) } } },
        Modifier.fillMaxWidth().testTag("bill-price-go"),
        enabled = prices.all { it.second != null },
        primary = true,
        height = 56,
    )
}
