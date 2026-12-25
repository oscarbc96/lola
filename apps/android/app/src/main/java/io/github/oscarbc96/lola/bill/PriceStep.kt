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
import io.github.oscarbc96.lola.waiter.Sheet

/** Another price for a special order nobody has paid. */
@Composable
internal fun PriceSheet(repository: LolaRepository, name: String, onClose: () -> Unit, onPrice: (Long) -> Unit) {
    var typed by rememberSaveable { mutableStateOf("") }
    val price = repository.parseMoney(typed)
    Sheet(
        "bill-reprice-sheet",
        onClose = onClose,
        buttons = {
            Choice(repository.text("back"), onClose, Modifier.weight(1f))
            Choice(
                repository.text("bill-continue"),
                { price?.let(onPrice) },
                Modifier.weight(1f).testTag("bill-reprice-go"),
                enabled = price != null,
                primary = true,
            )
        },
    ) {
        Text(name, fontSize = 22.sp, fontWeight = FontWeight.Bold)
        OutlinedTextField(
            value = typed,
            onValueChange = { typed = it },
            modifier = Modifier.fillMaxWidth().testTag("bill-reprice-price"),
            placeholder = { Text(repository.text("special-price-example")) },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Decimal),
            singleLine = true,
        )
    }
}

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
