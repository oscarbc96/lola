package io.github.oscarbc96.lola.bill

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.refusalText
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.Choice
import kotlinx.coroutines.launch

/**
 * The bill just closed, with the way back while its table is not taken again.
 * Reopening keeps every payment.
 */
@Composable
internal fun BillClosedUndo(
    repository: LolaRepository,
    sitting: String,
    modifier: Modifier = Modifier,
    onGone: () -> Unit,
) {
    val flow = remember(sitting) { repository.bill(sitting) }
    val view by flow.collectOnMain()
    var refused by remember(sitting) { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()
    val shown = view ?: return
    if (!shown.closed || !shown.canReopen) return
    Column(modifier) {
        refused?.let { ConnectionBanner(it) }
        Choice(
            repository.text("bill-closed-undo", "name" to shown.tableName),
            {
                scope.launch {
                    val result = repository.act(Action.ReopenSitting(sitting))
                    if (result is ActResult.Refused) {
                        refused = repository.text(refusalText(result.refusal))
                    } else {
                        onGone()
                    }
                }
            },
            Modifier.fillMaxWidth().testTag("bill-closed-undo"),
            height = 56,
        )
    }
}
