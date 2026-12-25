package io.github.oscarbc96.lola.waiter.serve

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.foundation.layout.Row
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.ServeItem
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.ui.ConnectionBanner
import io.github.oscarbc96.lola.ui.collectOnMain
import io.github.oscarbc96.lola.waiter.Header
import io.github.oscarbc96.lola.waiter.table.Card

private val Green = Color(0xFF0A6847)
private val Dark = Color(0xFF13201B)

/** What the kitchen and the bar have ready, by table, oldest first. */
@Composable
internal fun ServeScreen(repository: LolaRepository, banner: String?, onBack: () -> Unit) {
    val view by repository.serve.collectOnMain()
    val pending by Serving.pending.collectOnMain()
    val left = view?.let { Serving.left(it.items, pending) }
    Scaffold(
        Modifier.testTag("serve-screen"),
        bottomBar = {
            val last = pending.lastOrNull() ?: return@Scaffold
            Surface(
                onClick = { Serving.undo(last) },
                modifier = Modifier.fillMaxWidth().navigationBarsPadding().padding(12.dp).testTag("undo-served"),
                shape = RoundedCornerShape(12.dp),
                color = Dark,
                contentColor = Color.White,
            ) {
                Box(Modifier.padding(18.dp), contentAlignment = Alignment.Center) {
                    Text(
                        repository.text("serve-undo", "name" to last.table),
                        fontSize = 18.sp,
                        fontWeight = FontWeight.Bold,
                    )
                }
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
            Header(repository, repository.text("serve-title"), onBack)
            banner?.let { ConnectionBanner(it) }
            if (left == null) return@Column
            if (left.isEmpty()) Text(repository.text("serve-all-done"), fontSize = 20.sp)
            left.groupBy { it.table to it.station }.values.forEach { items ->
                TableCard(repository, items) {
                    Serving.serve(repository, Taken(items.first().tableName, items))
                }
            }
        }
    }
}

@Composable
private fun TableCard(repository: LolaRepository, items: List<ServeItem>, onServed: () -> Unit) {
    val first = items.first()
    Box(Modifier.testTag("serve-card-${first.tableName}")) {
        Card {
            Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(
                    repository.text("serve-table", "name" to first.tableName),
                    fontSize = 28.sp,
                    fontWeight = FontWeight.Bold,
                )
                val since = items.mapNotNull { it.outAt }.minOrNull()
                Text(
                    if (first.station == Station.BAR) {
                        repository.text("serve-bar")
                    } else {
                        val minutes = since?.let { (System.currentTimeMillis() - it) / 60_000 } ?: 0
                        repository.text("serve-kitchen", "minutes" to minutes.coerceAtLeast(0).toString())
                    },
                    fontSize = 15.sp,
                )
                items.groupBy { it.name }.forEach { (name, equal) ->
                    Text("${equal.size}  $name", fontSize = 19.sp, fontWeight = FontWeight.SemiBold)
                }
                val label = repository.text("serve-done-at", "name" to first.tableName)
                Surface(
                    onClick = onServed,
                    modifier = Modifier
                        .fillMaxWidth()
                        .heightIn(min = 60.dp)
                        .testTag("served")
                        .semantics { contentDescription = label },
                    shape = RoundedCornerShape(12.dp),
                    color = Green,
                    contentColor = Color.White,
                ) {
                    Row(
                        Modifier.padding(16.dp),
                        horizontalArrangement = Arrangement.Center,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(Icons.Filled.Check, contentDescription = null)
                        Text(repository.text("serve-done"), fontSize = 20.sp, fontWeight = FontWeight.Bold)
                    }
                }
            }
        }
    }
}
