package io.github.oscarbc96.lola.network

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.net.wifi.WifiNetworkSuggestion
import android.os.Build
import android.provider.Settings
import androidx.activity.result.contract.ActivityResultContract
import androidx.annotation.ChecksSdkIntAtLeast
import androidx.annotation.RequiresApi

internal enum class WifiAnswer { JOINED, REFUSED, FAILED }

/** Android 11 and later can save a wifi for the person; before, they type the password. */
@get:ChecksSdkIntAtLeast(api = Build.VERSION_CODES.R)
internal val canSuggestWifi: Boolean get() = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R

private val SAVED = setOf(
    Settings.ADD_WIFI_RESULT_SUCCESS,
    Settings.ADD_WIFI_RESULT_ALREADY_EXISTS,
)

internal fun wifiAnswer(accepted: Boolean, results: List<Int>?): WifiAnswer = when {
    !accepted -> WifiAnswer.REFUSED
    results?.firstOrNull() in SAVED -> WifiAnswer.JOINED
    else -> WifiAnswer.FAILED
}

/** The name and the password of a wifi. */
internal class WifiKey(val name: String, val password: String)

/** The system dialog that saves a wifi and joins it. */
@RequiresApi(Build.VERSION_CODES.R)
internal class SaveWifi : ActivityResultContract<WifiKey, WifiAnswer>() {
    override fun createIntent(context: Context, input: WifiKey): Intent {
        val network = WifiNetworkSuggestion.Builder().setSsid(input.name)
        if (input.password.isNotEmpty()) network.setWpa2Passphrase(input.password)
        return Intent(Settings.ACTION_WIFI_ADD_NETWORKS)
            .putParcelableArrayListExtra(Settings.EXTRA_WIFI_NETWORK_LIST, arrayListOf(network.build()))
    }

    override fun parseResult(resultCode: Int, intent: Intent?): WifiAnswer = wifiAnswer(
        accepted = resultCode == Activity.RESULT_OK,
        results = intent?.getIntegerArrayListExtra(Settings.EXTRA_WIFI_NETWORK_RESULT_LIST),
    )
}
