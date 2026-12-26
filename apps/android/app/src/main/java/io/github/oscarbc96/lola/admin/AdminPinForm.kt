package io.github.oscarbc96.lola.admin

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.pairing.Problem
import io.github.oscarbc96.lola.theme.LolaThemeTokens
import io.github.oscarbc96.lola.ui.ConnectionBanner

/** The administration PIN, new or changed. It is typed twice and never read back. */
@Composable
internal fun AdminPinForm(repository: LolaRepository, saver: Saver, host: AdminHost, onClose: () -> Unit) {
    // Not saveable: it holds PINs.
    var draft by remember { mutableStateOf(AdminPinDraft()) }
    var problem by remember { mutableStateOf<String?>(null) }
    val title = repository.text("admin-pin-title")
    val leaveText = repository.text("admin-leave-text", "name" to title)
    val dirty = draft.pin.isNotEmpty() || draft.again.isNotEmpty()
    SideEffect { host.unsaved(leaveText.takeIf { dirty }) }
    val leave = { host.leave(leaveText.takeIf { dirty }, onClose) }
    BackHandler(onBack = leave)
    Column(
        Modifier.fillMaxSize().imePadding().verticalScroll(rememberScrollState()).padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        BackTitle(repository, title, leave)
        saver.problem?.let { ConnectionBanner(it) }
        Text(repository.text("admin-pin-help"))
        Field(
            repository.text("admin-staff-pin"),
            draft.pin,
            {
                draft = AdminPinDraft(it, draft.again)
                problem = null
            },
            Modifier.testTag("admin-pin-new"),
            hint = repository.text("admin-staff-pin-hint"),
            keyboard = KeyboardType.NumberPassword,
            transformation = PasswordVisualTransformation(),
        )
        Field(
            repository.text("admin-pin-again"),
            draft.again,
            {
                draft = AdminPinDraft(draft.pin, it)
                problem = null
            },
            Modifier.testTag("admin-pin-again"),
            keyboard = KeyboardType.NumberPassword,
            transformation = PasswordVisualTransformation(),
        )
        problem?.let { Problem(repository.text(it), Modifier.testTag("admin-pin-problem")) }
        Pill(
            repository.text("admin-save"),
            {
                problem = draft.problem
                draft.write()?.let {
                    saver.write(listOf(it)) {
                        host.unsaved(null)
                        onClose()
                    }
                }
            },
            Modifier.fillMaxWidth().testTag("admin-pin-save"),
            color = LolaThemeTokens.colors.primary,
            content = LolaThemeTokens.colors.onPrimary,
            enabled = draft.pin.isNotEmpty() && draft.again.isNotEmpty() && !saver.busy,
        )
    }
}

/** A house with no administration PIN cannot be entered again: said until it has one. */
@Composable
internal fun NoAdminPinCard(repository: LolaRepository, onOpen: () -> Unit, modifier: Modifier = Modifier) {
    Card(modifier) {
        Text(repository.text("admin-pin-none"))
        Pill(
            repository.text("admin-pin-set"),
            onOpen,
            Modifier.fillMaxWidth().testTag("admin-pin-notice"),
            color = LolaThemeTokens.colors.primary,
            content = LolaThemeTokens.colors.onPrimary,
        )
    }
}
