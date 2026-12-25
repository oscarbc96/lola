package io.github.oscarbc96.lola.bill

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.BillView
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ItemShare
import io.github.oscarbc96.lola.core.Refusal
import io.github.oscarbc96.lola.core.Rejection
import io.github.oscarbc96.lola.core.Split
import io.github.oscarbc96.lola.core.Why
import io.github.oscarbc96.lola.refusalText
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.Choice
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.Look
import io.github.oscarbc96.lola.waiter.Sheet
import io.github.oscarbc96.lola.waiter.Tabs
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private enum class Mode { EQUAL, ITEMS }

private const val DOUBLE_TAP_MILLIS = 600L

private fun rejectionText(rejection: Rejection): String = when (rejection) {
    Rejection.AlreadyPaid, Rejection.NothingDue -> "bill-already-paid"
    Rejection.BillChanged -> "bill-changed"
    Rejection.UnitPaid -> "bill-price-covered"
    else -> "refused-other"
}

private fun messageFor(refusal: Refusal): String =
    if (refusal is Refusal.Rules) rejectionText(refusal.rejection) else refusalText(refusal)

/**
 * The bill of a sitting, spec section 8: by items, in equal parts or both, for
 * the waiter and the bar. What is owed and what each part is come from the core.
 */
@Composable
internal fun BillScreen(
    repository: LolaRepository,
    sitting: String,
    banner: String?,
    onBack: () -> Unit,
    onClosed: () -> Unit,
) {
    BackHandler(onBack = onBack)
    val flow = remember(sitting) { repository.bill(sitting) }
    val view by flow.collectOnMain()
    val connection by repository.connection.collectOnMain()
    var mode by rememberSaveable { mutableStateOf(Mode.EQUAL) }
    // The number of people as typed; `null` while nobody has touched it.
    var people by rememberSaveable { mutableStateOf<String?>(null) }
    // The parts of each unit the person paying now takes.
    var picks by rememberSaveable { mutableStateOf(mapOf<String, Int>()) }
    // How a unit not paid yet is going to be shared.
    var shared by rememberSaveable { mutableStateOf(mapOf<String, Int>()) }
    var sharing by rememberSaveable { mutableStateOf<String?>(null) }
    var asking by rememberSaveable { mutableStateOf(false) }
    var closing by remember { mutableStateOf(false) }
    var message by rememberSaveable { mutableStateOf<String?>(null) }
    // Locked from a payment or an undo until a moment after it is done: the
    // second tap of a double tap would pay or undo whatever moved under it.
    var locked by remember { mutableStateOf(false) }
    var repricing by rememberSaveable { mutableStateOf<String?>(null) }
    // The prices typed for special orders, by the first unit of their row.
    var prices by rememberSaveable { mutableStateOf(mapOf<String, String>()) }
    val scope = rememberCoroutineScope()

    fun act(action: Action, refused: () -> Unit = {}, done: () -> Unit = {}) {
        message = null
        scope.launch {
            val result = repository.act(action)
            if (result is ActResult.Refused) {
                message = messageFor(result.refusal)
                refused()
            } else {
                done()
            }
        }
    }

    fun once(action: Action, refused: () -> Unit = {}) {
        if (locked) return
        locked = true
        message = null
        scope.launch {
            val result = repository.act(action)
            if (result is ActResult.Refused) {
                message = messageFor(result.refusal)
                refused()
            }
            delay(DOUBLE_TAP_MILLIS)
            locked = false
        }
    }

    // `amount` and `due` are what the screen shows: the core refuses any other.
    fun pay(split: Split, amount: Long, due: Long) {
        if (locked) return
        val before = picks
        // Cleared first: paying them must not read as somebody else paying them.
        picks = emptyMap()
        // Refused: what was chosen comes back, less what has been paid meanwhile.
        once(Action.Pay(sitting, split, amount, due), refused = {
            picks = view?.let { payable(before, it, shared) } ?: before
        })
    }

    // What somebody else paid or took off while it was chosen here.
    LaunchedEffect(view) {
        val shown = view ?: return@LaunchedEffect
        val lines = shown.lines.associateBy { it.unit }
        val gone = picks - payable(picks, shown, shared).keys
        if (gone.isEmpty()) return@LaunchedEffect
        if (gone.keys.any { (lines[it]?.sharesPaid ?: 0u) > 0u }) message = "bill-already-paid"
        picks = picks - gone.keys
    }

    // The server said no to a payment of this table made on this device.
    val table = view?.table
    val problem = connection?.problems?.firstOrNull {
        val why = it.why
        it.table == table && why is Why.Rejected &&
            (why.rejection == Rejection.AlreadyPaid || why.rejection == Rejection.BillChanged)
    }
    LaunchedEffect(problem) {
        val why = problem?.why as? Why.Rejected ?: return@LaunchedEffect
        message = rejectionText(why.rejection)
        repository.act(Action.Dismiss(problem.command))
    }

    Box(Modifier.fillMaxSize()) {
        val shown = view
        Scaffold(
            // Nothing of the bill stays under the keyboard.
            Modifier.imePadding().testTag("bill-screen"),
            bottomBar = {
                Column(
                    Modifier.fillMaxWidth().navigationBarsPadding().padding(12.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (shown != null && !shown.closed && shown.unpriced != null) {
                        val asked = shown.rows.filter { it.price == null }
                        val typed = asked.map { row ->
                            row to prices[row.units.first()]?.let(repository::parseMoney)
                        }
                        Choice(
                            repository.text("bill-continue"),
                            {
                                typed.forEach { (row, price) ->
                                    price?.let {
                                        row.units.forEach { unit -> act(Action.SetSpecialPrice(sitting, unit, price)) }
                                    }
                                }
                            },
                            Modifier.fillMaxWidth().testTag("bill-price-go"),
                            enabled = typed.all { it.second != null },
                            primary = true,
                            height = 56,
                        )
                    }
                    if (shown != null && !shown.closed && shown.unpriced == null) {
                        Row(
                            Modifier.fillMaxWidth().semantics(mergeDescendants = true) {}.testTag("bill-left"),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(repository.text("bill-left"), Modifier.weight(1f), fontSize = 18.sp)
                            Text(repository.money(shown.due), fontSize = 24.sp, fontWeight = FontWeight.Bold)
                        }
                        if (mode == Mode.ITEMS && shown.due > 0) {
                            val items = picks.mapNotNull { (unit, taken) ->
                                val line = shown.lines.find { it.unit == unit } ?: return@mapNotNull null
                                val of = if (line.sharesPaid > 0u) line.shares else (shared[unit]?.toUInt() ?: 1u)
                                ItemShare(unit, taken.toUInt(), of)
                            }
                            val split = Split.Items(items)
                            val amount = if (items.isEmpty()) null else repository.quote(sitting, split)
                            Choice(
                                amount?.let {
                                    repository.text("bill-charge-next", "amount" to repository.money(it))
                                } ?: repository.text("bill-choose"),
                                { amount?.let { pay(split, it, shown.due) } },
                                Modifier.fillMaxWidth().testTag("bill-pay"),
                                // Units that cost nothing leave nothing to pay.
                                enabled = !locked && amount != null && amount > 0,
                                primary = true,
                                height = 60,
                            )
                        } else {
                            Choice(
                                repository.text("bill-close"),
                                {
                                    if (shown.unserved.isNotEmpty() || shown.unsent) {
                                        asking = true
                                    } else {
                                        closing = true
                                        act(Action.CloseSitting(sitting), { closing = false }, onClosed)
                                    }
                                },
                                Modifier.fillMaxWidth().testTag("bill-close"),
                                // The second tap of the last payment lands here.
                                enabled = !locked && shown.due == 0L && shown.canClose,
                                primary = true,
                                height = 60,
                            )
                        }
                    }
                    Text(
                        repository.text("bill-no-receipt"),
                        Modifier.fillMaxWidth().testTag("bill-no-receipt"),
                        fontSize = 14.sp,
                        textAlign = TextAlign.Center,
                    )
                }
            },
        ) { padding ->
            Column(
                Modifier
                    .fillMaxSize()
                    .padding(padding)
                    .verticalScroll(rememberScrollState())
                    .padding(12.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Header(
                    repository,
                    shown?.let { repository.text("bill-title", "name" to it.tableName) }.orEmpty(),
                    onBack,
                ) {
                    shown?.let { Text(repository.money(it.total), fontSize = 26.sp, fontWeight = FontWeight.Bold) }
                }
                banner?.let { ConnectionBanner(it) }
                message?.let { Message(repository.text(it)) }
                if (shown == null) return@Column
                if (shown.closed) {
                    if (!closing) Text(repository.text("bill-was-closed"), fontSize = 18.sp)
                    return@Column
                }
                if (shown.unpriced != null) {
                    PriceStep(repository, shown, prices) { unit, typed -> prices = prices + (unit to typed) }
                    return@Column
                }
                Tabs {
                    Choice(
                        repository.text("bill-mode-equal"),
                        { mode = Mode.EQUAL },
                        Modifier.weight(1f).testTag("bill-mode-equal"),
                        chosen = mode == Mode.EQUAL,
                        look = Look.TAB,
                    )
                    Choice(
                        repository.text("bill-mode-items"),
                        { mode = Mode.ITEMS },
                        Modifier.weight(1f).testTag("bill-mode-items"),
                        chosen = mode == Mode.ITEMS,
                        look = Look.TAB,
                    )
                }
                val undo = { payment: String -> once(Action.UndoPayment(sitting, payment)) }
                if (mode == Mode.EQUAL) {
                    EqualParts(
                        repository,
                        shown,
                        typed = people,
                        onTyped = { people = it },
                        onPay = { parts, amount, due -> pay(Split.Equal(parts), amount, due) },
                        onUndo = undo,
                        locked = locked,
                    )
                } else {
                    Items(
                        repository,
                        shown,
                        picks = picks,
                        shared = shared,
                        onPicks = {
                            message = null
                            picks = it
                        },
                        onShare = { sharing = it },
                        onReprice = { repricing = it },
                        onEqual = { mode = Mode.EQUAL },
                    )
                }
                // The equal parts have their own tiles to undo them.
                val listed = shown.payments.filter { mode == Mode.ITEMS || it.parts == null }
                Payments(repository, listed, locked, undo)
            }
        }
        sharing?.let { unit ->
            val name = shown?.lines?.find { it.unit == unit }?.name.orEmpty()
            SplitSheet(repository, name, onClose = { sharing = null }) { of ->
                sharing = null
                picks = picks - unit
                shared = if (of == null) shared - unit else shared + (unit to of)
            }
        }
        repricing?.let { first ->
            val row = shown?.rows?.find { first in it.units } ?: return@let
            // The price is set on every unit of the row.
            val name = if (row.units.size > 1) "${row.units.size} × ${row.name}" else row.name
            PriceSheet(repository, name, onClose = { repricing = null }) { price ->
                repricing = null
                row.units.forEach { act(Action.SetSpecialPrice(sitting, it, price)) }
            }
        }
        if (asking && shown != null) {
            Sheet(
                "bill-confirm-sheet",
                onClose = { asking = false },
                buttons = {
                    Choice(repository.text("back"), { asking = false }, Modifier.weight(1f))
                    Choice(
                        repository.text("bill-close-yes"),
                        {
                            asking = false
                            closing = true
                            act(Action.CloseSitting(sitting), { closing = false }, onClosed)
                        },
                        Modifier.weight(1f).testTag("bill-confirm"),
                        look = Look.DANGER,
                    )
                },
            ) {
                Text(
                    repository.text("bill-close-ask", "name" to shown.tableName),
                    fontSize = 22.sp,
                    fontWeight = FontWeight.Bold,
                )
                if (shown.unserved.isNotEmpty()) {
                    val items = shown.unserved.joinToString { "${it.count} ${it.name}" }
                    Text(repository.text("bill-unserved", "items" to items), fontSize = 18.sp)
                }
                if (shown.unsent) Text(repository.text("bill-unsent"), fontSize = 18.sp)
            }
        }
    }
}

/** What of the picks can still be paid. */
private fun payable(picks: Map<String, Int>, view: BillView, shared: Map<String, Int>): Map<String, Int> {
    val lines = view.lines.associateBy { it.unit }
    return picks.filter { (unit, taken) ->
        val line = lines[unit] ?: return@filter false
        taken <= open(line.shares, line.sharesPaid, shared[unit])
    }
}

/** How many parts of a unit are still to be paid. */
internal fun open(shares: UInt, sharesPaid: UInt, chosen: Int?): Int =
    if (sharesPaid > 0u) (shares - sharesPaid).toInt() else chosen ?: 1
