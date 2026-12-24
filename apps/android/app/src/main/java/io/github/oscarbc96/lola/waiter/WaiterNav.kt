package io.github.oscarbc96.lola.waiter

import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.waiter.order.OrderScreen
import io.github.oscarbc96.lola.waiter.review.ReviewScreen
import io.github.oscarbc96.lola.waiter.tables.TableScreen
import io.github.oscarbc96.lola.waiter.tables.TablesScreen
import kotlinx.coroutines.launch

private enum class Step { TABLE, ORDER, REVIEW }

/** The tables, one of them, its order and the last look before sending it. */
@Composable
internal fun WaiterNav(
    repository: LolaRepository,
    banner: String?,
    who: @Composable () -> Unit = {},
) {
    var table by rememberSaveable { mutableStateOf<String?>(null) }
    var step by rememberSaveable { mutableStateOf(Step.ORDER) }
    // Whether the order was opened from what the table already has.
    var fromTable by rememberSaveable { mutableStateOf(false) }
    var tab by rememberSaveable { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    // Waits for the core, never for the network: the next screen shows the change.
    val actThenLeave = { action: Action ->
        scope.launch {
            if (repository.act(action) !is ActResult.Refused) table = null
        }
        Unit
    }
    val open = table
    if (open == null) {
        TablesScreen(repository, banner, who) { tile ->
            table = tile.id
            step = if (tile.sitting == null) Step.ORDER else Step.TABLE
            fromTable = tile.sitting != null
            tab = null
        }
        return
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
            banner,
            onBack = back,
            onOrder = { step = Step.ORDER },
            onMove = actThenLeave,
        )

        Step.ORDER -> OrderScreen(
            repository,
            open,
            banner,
            tab = tab,
            onTab = { tab = it },
            onBack = back,
            onReview = { step = Step.REVIEW },
            onSend = actThenLeave,
        )

        Step.REVIEW -> ReviewScreen(repository, open, banner, onBack = back, onSend = actThenLeave)
    }
}
