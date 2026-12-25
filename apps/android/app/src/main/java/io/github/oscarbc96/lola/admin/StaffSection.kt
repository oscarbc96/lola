package io.github.oscarbc96.lola.admin

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Staff
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner

/** The waiters and their PINs. A PIN is never read back, nor kept once saved. */
@Composable
internal fun StaffSection(repository: LolaRepository, saver: Saver, host: AdminHost) {
    val staff by repository.adminStaff.collectAsState()
    // Not saveable: it holds PINs.
    var typed by remember { mutableStateOf(mapOf<String, StaffDraft>()) }
    var new by remember { mutableStateOf<String?>(null) }
    val all = staff ?: return
    val dirty = new != null || typed.any { (id, draft) ->
        val stored = all.find { it.id == id }
        stored != null && (draft.name != stored.name || draft.pin.isNotEmpty())
    }
    val leave = repository.text("admin-leave-text", "name" to repository.text("admin-nav-staff"))
    SideEffect { host.unsaved(leave.takeIf { dirty }) }

    Column(
        Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        saver.problem?.let { ConnectionBanner(it) }
        // The new one stays at the end until it is saved, then takes its place by name.
        val unsaved = new?.takeIf { id -> all.none { it.id == id } }
        val rows: List<Pair<String, Staff?>> = all.map { it.id to it } + listOfNotNull(unsaved?.let { it to null })
        rows.forEach { (id, stored) ->
            key(id) {
                val draft = typed[id] ?: StaffDraft(id, stored?.name.orEmpty())
                Waiter(
                    repository,
                    saver,
                    host,
                    stored,
                    draft,
                    change = { typed = typed + (id to it) },
                    done = {
                        typed = typed - id
                        if (new == id) new = null
                    },
                )
            }
        }
        // A new one saved without its PIN is a waiter as any other.
        SideEffect { if (new != null && unsaved == null && typed[new]?.pin.isNullOrEmpty()) new = null }
        Pill(
            repository.text("admin-staff-add"),
            { new = repository.newId() },
            Modifier.fillMaxWidth().testTag("staff-add"),
            icon = Icons.Filled.Add,
            enabled = new == null,
        )
    }
}

@Composable
private fun Waiter(
    repository: LolaRepository,
    saver: Saver,
    host: AdminHost,
    stored: Staff?,
    draft: StaffDraft,
    change: (StaffDraft) -> Unit,
    done: () -> Unit,
) {
    val tag = if (stored == null) "staff-new" else "staff-${stored.name}"
    val actions = draft.writes(stored)
    Card {
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            Field(
                repository.text("article-name"),
                draft.name,
                { change(draft.copy(name = it)) },
                Modifier.weight(1f).testTag("$tag-name"),
            )
            Field(
                repository.text("admin-staff-pin"),
                draft.pin,
                { change(draft.copy(pin = it)) },
                Modifier.weight(1f).testTag("$tag-pin"),
                hint = repository.text("admin-staff-pin-hint"),
                keyboard = KeyboardType.NumberPassword,
                transformation = PasswordVisualTransformation(),
            )
            val title = repository.text("admin-staff-remove-title", "name" to stored?.name.orEmpty())
            val text = repository.text("admin-staff-remove-text")
            val yes = repository.text("admin-remove")
            IconButton(
                onClick = {
                    if (stored == null) return@IconButton done()
                    host.confirm(
                        Confirm(title, text, yes, danger = true) {
                            saver.write(listOf(Action.RemoveStaff(stored.id)), done)
                        },
                    )
                },
                Modifier.testTag("staff-delete-${stored?.name.orEmpty()}"),
            ) {
                Icon(Icons.Filled.Delete, title)
            }
        }
        if (stored == null || draft.name != stored.name || draft.pin.isNotEmpty()) {
            Pill(
                repository.text("admin-save"),
                { actions?.let { saver.write(it, done) } },
                Modifier.fillMaxWidth().testTag("$tag-save"),
                color = LolaThemeTokens.colors.primary,
                content = LolaThemeTokens.colors.onPrimary,
                enabled = actions != null && !saver.busy,
            )
        }
    }
}
