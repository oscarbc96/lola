package io.github.oscarbc96.lola.bill

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.BillRowView
import io.github.oscarbc96.lola.core.BillView
import io.github.oscarbc96.lola.core.EqualSplit
import io.github.oscarbc96.lola.core.ItemShare
import io.github.oscarbc96.lola.core.PaymentView
import io.github.oscarbc96.lola.core.Split
import io.github.oscarbc96.lola.theme.LolaLight
import io.github.oscarbc96.lola.theme.LolaMinTouchTarget
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.columns
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Look
import io.github.oscarbc96.lola.waiter.Sheet

/** Two digits of people, or of parts of a bottle. */
private fun digits(text: String): String = text.filter(Char::isDigit).take(2)

@Composable
internal fun Message(text: String) {
    Surface(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = LolaThemeTokens.colors.amber,
        contentColor = LolaLight.ink,
    ) {
        Row(
            Modifier.padding(12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Warning, contentDescription = null)
            Text(text, Modifier.testTag("bill-message"), fontSize = 17.sp, fontWeight = FontWeight.Bold)
        }
    }
}

/** How many are paying, what each one pays and who has paid. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun EqualParts(
    repository: LolaRepository,
    view: BillView,
    typed: String?,
    onTyped: (String) -> Unit,
    onPay: (parts: UInt, amount: Long, due: Long) -> Unit,
    onUndo: (String) -> Unit,
    locked: Boolean,
) {
    val paid = view.payments.filter { it.parts != null }
    val split = repository.equalSplit(view.sitting, typed) ?: return
    val parts = split.parts
    Surface(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(16.dp),
        color = LolaThemeTokens.colors.surface,
        contentColor = LolaThemeTokens.colors.ink,
    ) {
        Column(Modifier.padding(12.dp)) {
            People(repository, split, typed ?: split.people?.toString().orEmpty(), onTyped)
            // Once all is paid, what each one paid.
            Each(repository, parts.ifEmpty { paid.map { it.amount } })
        }
    }
    if (view.itemsPaid > 0) {
        Text(repository.text("bill-items-paid", "amount" to repository.money(view.itemsPaid)))
    }
    if (paid.isEmpty() && parts.isEmpty()) return
    Text(repository.text("bill-tap-paid"), fontWeight = FontWeight.SemiBold)
    FlowRow(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
        maxItemsInEachRow = 3,
    ) {
        paid.forEach { payment ->
            Part(
                repository.text("bill-paid"),
                repository.money(payment.amount),
                done = true,
                enabled = payment.canUndo && !locked,
                Modifier.weight(1f).testTag("bill-part-paid"),
            ) { onUndo(payment.id) }
        }
        parts.forEachIndexed { index, amount ->
            val number = paid.size + index + 1
            Part(
                repository.text("bill-person", "number" to number.toString()),
                repository.money(amount),
                done = false,
                enabled = !locked,
                Modifier.weight(1f).testTag("bill-part"),
            ) { onPay(parts.size.toUInt(), parts.first(), split.due) }
        }
        // The last row keeps the columns of the others.
        repeat((3 - (paid.size + parts.size) % 3) % 3) { Spacer(Modifier.weight(1f)) }
    }
}

/** How many are paying, typed or one by one. */
@Composable
private fun People(repository: LolaRepository, split: EqualSplit, text: String, onTyped: (String) -> Unit) {
    Row(
        Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Choice(
            "−",
            { onTyped(split.fewer.toString()) },
            Modifier
                .width(64.dp)
                .testTag("bill-people-less")
                .semantics { contentDescription = repository.text("bill-people-less") },
            height = 64,
            look = Look.QUIET,
            size = 34.sp,
        )
        OutlinedTextField(
            value = text,
            onValueChange = { onTyped(digits(it)) },
            modifier = Modifier.weight(1f).widthIn(max = 160.dp).testTag("bill-people"),
            textStyle = TextStyle(fontSize = 32.sp, textAlign = TextAlign.Center),
            label = { Text(repository.text("bill-people")) },
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
            singleLine = true,
        )
        Choice(
            "+",
            { onTyped(split.more.toString()) },
            Modifier
                .width(64.dp)
                .testTag("bill-people-more")
                .semantics { contentDescription = repository.text("bill-people-more") },
            height = 64,
            look = Look.QUIET,
            size = 34.sp,
        )
    }
}

/** What each one pays, and who pays a cent more. */
@Composable
private fun Each(repository: LolaRepository, each: List<Long>) {
    val amounts = each.sortedDescending().groupBy { it }.entries.toList()
    val most = amounts.firstOrNull() ?: return
    Column(Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.testTag("bill-each")) {
        Text(
            repository.money(most.key),
            Modifier.fillMaxWidth(),
            fontSize = 56.sp,
            lineHeight = 62.sp,
            fontWeight = FontWeight.Bold,
            textAlign = TextAlign.Center,
        )
        val note = when (amounts.size) {
            1 -> repository.text("bill-per-person")
            2 -> repository.text(
                "bill-uneven",
                "first" to most.value.size.toString(),
                "amount" to repository.money(most.key),
                "second" to amounts[1].value.size.toString(),
                "rest" to repository.money(amounts[1].key),
            )
            // Parts paid among other numbers of people.
            else -> null
        }
        note?.let { Text(it, Modifier.fillMaxWidth(), textAlign = TextAlign.Center) }
    }
}

@Composable
private fun Part(
    title: String,
    amount: String,
    done: Boolean,
    enabled: Boolean,
    modifier: Modifier,
    onClick: () -> Unit,
) {
    val colors = LolaThemeTokens.colors
    Surface(
        onClick = onClick,
        enabled = enabled,
        modifier = modifier.heightIn(min = 72.dp).semantics { selected = done },
        shape = RoundedCornerShape(12.dp),
        color = if (done) colors.primary else colors.surface,
        contentColor = if (done) colors.onPrimary else colors.ink,
    ) {
        Column(Modifier.padding(8.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                if (done) Icon(Icons.Filled.Check, contentDescription = null)
                Text(title, fontWeight = FontWeight.SemiBold)
            }
            Text(amount, fontSize = 18.sp, fontWeight = FontWeight.Bold)
        }
    }
}

/** What each one pays of what they had. */
@Composable
internal fun Items(
    repository: LolaRepository,
    view: BillView,
    picks: Map<String, Int>,
    shared: Map<String, Int>,
    onPicks: (Map<String, Int>) -> Unit,
    onShare: (String) -> Unit,
    onReprice: (String) -> Unit,
    onEqual: () -> Unit,
) {
    // A unit being shared here leaves the row of the others.
    val rows = view.rows.flatMap { row ->
        val (apart, together) = row.units.partition { row.sharesPaid == 0u && it in shared }
        apart.map { row.copy(units = listOf(it)) } +
            if (together.isEmpty()) emptyList() else listOf(row.copy(units = together))
    }
    fun openOf(row: BillRowView, unit: String): Int = open(row.shares, row.sharesPaid, shared[unit])
    if (view.onlyEqual) {
        Message(repository.text("bill-only-equal"))
        Choice(
            repository.text("bill-mode-equal"),
            onEqual,
            Modifier.fillMaxWidth().testTag("bill-use-equal"),
        )
    } else if (view.due > 0) {
        val number = view.payments.size + 1
        Text(repository.text("bill-tap-items", "number" to number.toString()), fontWeight = FontWeight.SemiBold)
    }
    rows.forEach { row ->
        val left = row.units.sumOf { openOf(row, it) }
        val taken = row.units.sumOf { picks[it] ?: 0 }
        val of = if (row.sharesPaid > 0u) row.shares.toInt() else shared[row.units.first()] ?: 1
        val name = if (row.units.size > 1) "${row.units.size} × ${row.name}" else row.name
        val info = when {
            left == 0 -> repository.text("bill-paid")
            taken > 0 && of > 1 ->
                repository.text("bill-picked-parts", "taken" to taken.toString(), "count" to left.toString())
            taken > 0 -> repository.text("bill-picked", "taken" to taken.toString(), "left" to left.toString())
            of > 1 -> repository.text("bill-parts-left", "count" to left.toString())
            else -> repository.text("bill-units-left", "count" to left.toString())
        }
        // What is picked of the row, or its next part; once paid, what it cost.
        val picked = row.units.mapNotNull { unit -> picks[unit]?.let { unit to it } }
        val asked = picked.ifEmpty { listOfNotNull(row.units.firstOrNull { openOf(row, it) > 0 }?.let { it to 1 }) }
        val price = if (left == 0) {
            row.paid.takeIf { it > 0 } ?: row.total
        } else {
            val items = asked.map { (unit, parts) -> ItemShare(unit, parts.toUInt(), of.toUInt()) }
            // Nothing left to pay on the table: what these would cost.
            repository.quote(view.sitting, Split.Items(items))
                ?: row.price?.let { each -> asked.sumOf { (_, parts) -> (each * parts + of - 1) / of } }
        }
        Row(
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            val colors = LolaThemeTokens.colors
            // Beside large text there is no room for the price.
            val stacked = columns(2) == 1
            Surface(
                onClick = {
                    val next = row.units.firstOrNull { (picks[it] ?: 0) < openOf(row, it) }
                    onPicks(
                        if (next == null) picks - row.units.toSet() else picks + (next to (picks[next] ?: 0) + 1),
                    )
                },
                enabled = left > 0,
                modifier = Modifier
                    .weight(1f)
                    .heightIn(min = 60.dp)
                    .semantics { selected = taken > 0 }
                    .testTag(if (left > 0) "bill-row" else "bill-row-paid"),
                shape = RoundedCornerShape(12.dp),
                color = when {
                    taken > 0 -> colors.primary
                    left == 0 -> colors.disabled
                    else -> colors.surface
                },
                contentColor = when {
                    taken > 0 -> colors.onPrimary
                    left == 0 -> colors.onDisabled
                    else -> colors.ink
                },
            ) {
                Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
                    if (taken > 0 || left == 0) Icon(Icons.Filled.Check, contentDescription = null)
                    Column(Modifier.weight(1f).padding(horizontal = 8.dp)) {
                        Text(name, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
                        Text(info, fontSize = 14.sp)
                        if (stacked) price?.let { Text(repository.money(it), fontSize = 18.sp) }
                    }
                    if (!stacked) price?.let { Text(repository.money(it), fontSize = 18.sp) }
                }
            }
            if (left > 0) {
                Choice(
                    if (of > 1) {
                        repository.text("bill-between", "number" to of.toString())
                    } else {
                        repository.text("bill-share")
                    },
                    { onShare(row.units.firstOrNull { (picks[it] ?: 0) == 0 } ?: row.units.first()) },
                    Modifier
                        .testTag("bill-share")
                        .semantics { contentDescription = repository.text("bill-share-of", "name" to row.name) },
                    enabled = row.sharesPaid == 0u,
                    height = 60,
                    look = Look.QUIET,
                )
            }
        }
        if (row.special) {
            Choice(
                repository.text("bill-reprice"),
                { onReprice(row.units.first()) },
                Modifier.fillMaxWidth().testTag("bill-reprice"),
                height = LolaMinTouchTarget.value.toInt(),
            )
        }
    }
}

/** What has been paid, each with the way back. */
@Composable
internal fun Payments(
    repository: LolaRepository,
    payments: List<PaymentView>,
    locked: Boolean,
    onUndo: (String) -> Unit,
) {
    if (payments.isEmpty()) return
    Text(repository.text("bill-payments"), fontWeight = FontWeight.Bold)
    payments.forEach { payment ->
        Row(verticalAlignment = Alignment.CenterVertically) {
            val what = payment.parts?.let { repository.text("bill-equal-part", "number" to it.toString()) }
                ?: payment.names.joinToString()
            Column(Modifier.weight(1f)) {
                Text(repository.money(payment.amount), fontWeight = FontWeight.Bold)
                Text(what, fontSize = 14.sp)
            }
            Choice(
                repository.text("undo"),
                { onUndo(payment.id) },
                Modifier.testTag("bill-payment-undo"),
                enabled = payment.canUndo && !locked,
                height = LolaMinTouchTarget.value.toInt(),
            )
        }
    }
}

/** Among how many a unit is shared: a tap up to eight, more are typed. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
internal fun SplitSheet(
    repository: LolaRepository,
    name: String,
    onClose: () -> Unit,
    onSplit: (Int?) -> Unit,
) {
    var more by rememberSaveable { mutableStateOf(false) }
    var typed by rememberSaveable { mutableStateOf("") }
    val number = typed.toIntOrNull() ?: 0
    Sheet(
        "bill-split",
        onClose = onClose,
        buttons = {
            Choice(
                repository.text("bill-split-none"),
                { onSplit(null) },
                Modifier.weight(1f).testTag("split-none"),
            )
            if (more) {
                Choice(
                    if (number > 1) {
                        repository.text("bill-between", "number" to number.toString())
                    } else {
                        repository.text("bill-share")
                    },
                    { onSplit(number) },
                    Modifier.weight(1f).testTag("split-more-go"),
                    enabled = number > 1,
                    primary = true,
                )
            }
        },
    ) {
        Text(repository.text("bill-split-ask", "name" to name), fontSize = 22.sp, fontWeight = FontWeight.Bold)
        if (more) {
            OutlinedTextField(
                value = typed,
                onValueChange = { typed = digits(it) },
                modifier = Modifier.fillMaxWidth().testTag("split-count"),
                label = { Text(repository.text("bill-split-how-many")) },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                singleLine = true,
            )
        } else {
            FlowRow(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
                maxItemsInEachRow = 4,
            ) {
                (2..8).forEach {
                    Choice("$it", { onSplit(it) }, Modifier.weight(1f).testTag("split-$it"), height = 64)
                }
                Choice(
                    "+",
                    { more = true },
                    Modifier
                        .weight(1f)
                        .testTag("split-more")
                        .semantics { contentDescription = repository.text("bill-split-more") },
                    height = 64,
                )
            }
        }
    }
}
