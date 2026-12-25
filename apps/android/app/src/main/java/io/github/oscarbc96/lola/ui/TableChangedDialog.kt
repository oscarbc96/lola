package io.github.oscarbc96.lola.ui

import androidx.compose.foundation.layout.heightIn
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.github.oscarbc96.lola.LolaRepository

/** The core would not send an order written for people who may have left. */
@Composable
internal fun TableChangedDialog(
    repository: LolaRepository,
    onSend: () -> Unit,
    onDiscard: () -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        text = { Text(repository.text("order-table-changed"), fontSize = 18.sp) },
        confirmButton = {
            Button(onClick = onSend, modifier = Modifier.heightIn(min = 48.dp).testTag("order-send-anyway")) {
                Text(repository.text("order-send-anyway"), fontSize = 18.sp)
            }
        },
        dismissButton = {
            TextButton(onClick = onDiscard, modifier = Modifier.heightIn(min = 48.dp).testTag("order-discard")) {
                Text(repository.text("order-discard"), fontSize = 18.sp)
            }
        },
    )
}
