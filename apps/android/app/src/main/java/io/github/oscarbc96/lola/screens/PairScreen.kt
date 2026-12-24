package io.github.oscarbc96.lola.screens

import android.os.Build
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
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
import io.github.oscarbc96.lola.PairViewModel
import io.github.oscarbc96.lola.ui.ConnectionBanner

/** Linking by hand: join the wifi, then type the address and the code. */
@Composable
internal fun PairScreen(repository: LolaRepository, pairing: PairViewModel, banner: String?) {
    var address by rememberSaveable { mutableStateOf("") }
    var code by rememberSaveable { mutableStateOf("") }
    var name by rememberSaveable { mutableStateOf(Build.MODEL) }
    Scaffold { padding ->
        Column(
            Modifier
                .fillMaxSize()
                .padding(padding)
                .imePadding()
                .verticalScroll(rememberScrollState())
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            banner?.let { ConnectionBanner(it) }
            Text(repository.text("pair-title"), fontSize = 28.sp, fontWeight = FontWeight.Bold)
            Text(repository.text("pair-help"))
            OutlinedTextField(
                value = address,
                onValueChange = { address = it },
                modifier = Modifier.fillMaxWidth().testTag("pair-address"),
                label = { Text(repository.text("pair-address")) },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri),
                singleLine = true,
            )
            OutlinedTextField(
                value = code,
                onValueChange = { code = it },
                modifier = Modifier.fillMaxWidth().testTag("pair-code"),
                label = { Text(repository.text("pair-code")) },
                keyboardOptions = KeyboardOptions(autoCorrectEnabled = false),
                singleLine = true,
            )
            OutlinedTextField(
                value = name,
                onValueChange = { name = it },
                modifier = Modifier.fillMaxWidth(),
                label = { Text(repository.text("pair-name")) },
                singleLine = true,
            )
            pairing.error?.let { Text(it, fontWeight = FontWeight.SemiBold) }
            Button(
                onClick = { pairing.pair(address, code, name) },
                enabled = !pairing.busy && address.isNotBlank() && code.isNotBlank(),
                modifier = Modifier.fillMaxWidth().heightIn(min = 56.dp).testTag("pair-button"),
            ) {
                Text(repository.text("pair-button"), fontSize = 18.sp)
            }
        }
    }
}
