package io.github.oscarbc96.lola.waiter

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.refusalText
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.waiter.order.OrderScreen
import io.github.oscarbc96.lola.waiter.review.ReviewScreen
import io.github.oscarbc96.lola.waiter.serve.ServeScreen
import io.github.oscarbc96.lola.waiter.table.TableScreen
import io.github.oscarbc96.lola.waiter.tables.TablesScreen
import kotlinx.coroutines.launch

private enum class Step { TABLE, ORDER, REVIEW }

/** The tables, one of them, its order and the last look before sending it. */
@Composable
internal fun WaiterNav(
    repository: LolaRepository,
    banner: String?,
    who: @Composable () -> Unit = {},
    frame: @Composable (onList: Boolean, content: @Composable () -> Unit) -> Unit = { _, content -> content() },
) {
    var table by rememberSaveable { mutableStateOf<String?>(null) }
    var step by rememberSaveable { mutableStateOf(Step.ORDER) }
    // Whether the order was opened from what the table already has.
    var fromTable by rememberSaveable { mutableStateOf(false) }
    var tab by rememberSaveable { mutableStateOf<String?>(null) }
    var serving by rememberSaveable { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    // Why the last thing asked was not done. It goes with the next step.
    var refused by remember(table, step) { mutableStateOf<String?>(null) }
    // Waits for the core, never for the network: the next screen shows the change.
    val actThen = { action: Action, done: () -> Unit ->
        scope.launch {
            val result = repository.act(action)
            if (result is ActResult.Refused) {
                refused = repository.text(refusalText(result.refusal))
            } else {
                done()
            }
        }
        Unit
    }
    val actThenLeave = { action: Action -> actThen(action) { table = null } }
    val told = refused ?: banner
    val open = table
    frame(open == null && !serving) {
        if (open == null && serving) {
            BackHandler { serving = false }
            ServeScreen(repository, banner) { serving = false }
            return@frame
        }
        if (open == null) {
            TablesScreen(repository, banner, who, onServe = { serving = true }) { tile ->
                table = tile.id
                step = if (tile.sitting == null) Step.ORDER else Step.TABLE
                fromTable = tile.sitting != null
                tab = null
            }
            return@frame
        }
        val back: () -> Unit = {
            when {
                step == Step.REVIEW -> step = Step.ORDER
                step == Step.ORDER && fromTable -> step = Step.TABLE
                else -> table = null
            }
        }
        BackHandler { back() }
        when (step) {
            Step.TABLE -> TableScreen(
                repository,
                open,
                told,
                onBack = back,
                onOrder = { step = Step.ORDER },
                onMove = actThenLeave,
                onRepeat = { actThen(Action.RepeatRound(open)) {} },
            )

            Step.ORDER -> OrderScreen(
                repository,
                open,
                told,
                tab = tab,
                onTab = { tab = it },
                onBack = back,
                onReview = { step = Step.REVIEW },
                onSend = actThenLeave,
            )

            Step.REVIEW -> ReviewScreen(repository, open, told, onBack = back, onSend = actThenLeave)
        }
    }
}
