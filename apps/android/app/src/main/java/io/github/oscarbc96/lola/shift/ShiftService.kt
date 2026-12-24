package io.github.oscarbc96.lola.shift

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.IBinder
import android.os.PowerManager
import android.util.Log
import io.github.oscarbc96.lola.LolaApplication
import io.github.oscarbc96.lola.LolaRepository
import io.github.oscarbc96.lola.MainActivity
import io.github.oscarbc96.lola.Opened
import io.github.oscarbc96.lola.R
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.network.LocalNetwork
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.launch

internal const val READY_CHANNEL = "ready"
private const val APP_NAME = "Lola"
private const val SHIFT_CHANNEL = "shift"
private const val SHIFT_ID = 1
private const val READY_ID = 2
private val VIBRATION = longArrayOf(0, 400, 200, 400)

/** Whether a waiter works on this device now. */
internal val ConnectionView.shiftOn: Boolean get() = role == Role.WAITER && staff != null

/**
 * Keeps the link alive during the shift, with the screen off or another app in
 * front, and vibrates when something is ready. It ends with the shift.
 */
class ShiftService : Service() {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val notifications by lazy { getSystemService(NotificationManager::class.java) }
    private val tracker = ReadyTracker()
    private var work: Job? = null
    private var cpu: PowerManager.WakeLock? = null
    private var wifi: WifiManager.WifiLock? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        // The name for a person comes with the catalog, a moment later.
        channel(SHIFT_CHANNEL, APP_NAME, NotificationManager.IMPORTANCE_LOW)
        try {
            startForeground(SHIFT_ID, shift(null), ServiceInfo.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE)
        } catch (e: IllegalStateException) {
            // Android does not let it start from the background: the app starts it when it opens.
            Log.w("ShiftService", "not started", e)
            stopSelf()
            return START_NOT_STICKY
        }
        if (work == null) {
            stayAwake()
            work = scope.launch { follow() }
        }
        return START_STICKY
    }

    override fun onDestroy() {
        scope.cancel()
        notifications.cancel(READY_ID)
        cpu?.takeIf { it.isHeld }?.release()
        wifi?.takeIf { it.isHeld }?.release()
    }

    private suspend fun follow() {
        val opened = (application as LolaApplication).opened.await().getOrNull() ?: return stopSelf()
        val repository = opened.repository
        channel(SHIFT_CHANNEL, repository.text("shift-channel"), NotificationManager.IMPORTANCE_LOW)
        channel(READY_CHANNEL, repository.text("ready-title"), NotificationManager.IMPORTANCE_HIGH)
        scope.launch {
            repository.serve.filterNotNull().collect { view ->
                show(repository, tracker.update(view.items.map { ReadyUnit(it.unit, it.name, it.tableName) }))
            }
        }
        followShift(opened)
    }

    private suspend fun followShift(opened: Opened) {
        val repository = opened.repository
        combine(repository.connection.filterNotNull(), opened.network.gate.state, ::Pair)
            .collect { (connection, permission) ->
                if (!connection.shiftOn) return@collect stopSelf()
                val text = when {
                    permission != LocalNetwork.GRANTED -> repository.text("permission-title")
                    else -> connection.banner
                        ?: repository.text("shift-on", "name" to connection.staffName.orEmpty())
                }
                notifications.notify(SHIFT_ID, shift(text))
            }
    }

    private fun show(repository: LolaRepository, notice: ReadyNotice) {
        when (notice) {
            ReadyNotice.Same -> Unit
            ReadyNotice.Clear -> notifications.cancel(READY_ID)
            is ReadyNotice.Show -> {
                val text = notice.units.joinToString("\n") {
                    repository.text("ready-line", "name" to it.name, "table" to it.table)
                }
                val notification = Notification.Builder(this, READY_CHANNEL)
                    .setSmallIcon(R.drawable.ic_ready)
                    .setContentTitle(repository.text("ready-title"))
                    .setContentText(text)
                    .setStyle(Notification.BigTextStyle().bigText(text))
                    .setCategory(Notification.CATEGORY_STATUS)
                    .setVisibility(Notification.VISIBILITY_PUBLIC)
                    .setOnlyAlertOnce(!notice.alert)
                    .setContentIntent(openApp())
                    .build()
                notifications.notify(READY_ID, notification)
            }
        }
    }

    private fun shift(text: String?): Notification = Notification.Builder(this, SHIFT_CHANNEL)
        .setSmallIcon(R.drawable.ic_ready)
        .setContentTitle(APP_NAME)
        .setContentText(text)
        .setOngoing(true)
        .setOnlyAlertOnce(true)
        .setContentIntent(openApp())
        .build()

    private fun openApp(): PendingIntent = PendingIntent.getActivity(
        this,
        0,
        Intent(this, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
        PendingIntent.FLAG_IMMUTABLE,
    )

    private fun channel(id: String, name: String, importance: Int) {
        val channel = NotificationChannel(id, name, importance)
        if (importance == NotificationManager.IMPORTANCE_HIGH) {
            channel.enableVibration(true)
            channel.vibrationPattern = VIBRATION
        }
        notifications.createNotificationChannel(channel)
    }

    /** Released when the shift ends; the wait of the link needs the processor and the wifi. */
    @Suppress("DEPRECATION", "WakelockTimeout") // The new wifi mode only works with the screen on.
    private fun stayAwake() {
        cpu = getSystemService(PowerManager::class.java)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "lola:shift")
            .apply { acquire() }
        wifi = getSystemService(WifiManager::class.java)
            .createWifiLock(WifiManager.WIFI_MODE_FULL_HIGH_PERF, "lola:shift")
            .apply { acquire() }
    }

    companion object {
        /** Only while the app is in front. */
        fun start(context: Context) {
            context.startForegroundService(Intent(context, ShiftService::class.java))
        }
    }
}
