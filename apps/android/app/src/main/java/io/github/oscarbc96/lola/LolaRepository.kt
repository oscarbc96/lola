package io.github.oscarbc96.lola

import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.ArticleTile
import io.github.oscarbc96.lola.core.BillView
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.CoreListener
import io.github.oscarbc96.lola.core.DailyMenu
import io.github.oscarbc96.lola.core.Device
import io.github.oscarbc96.lola.core.DraftView
import io.github.oscarbc96.lola.core.EqualSplit
import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.LinkedServer
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.MenuView
import io.github.oscarbc96.lola.core.PendingView
import io.github.oscarbc96.lola.core.Refusal
import io.github.oscarbc96.lola.core.RequestError
import io.github.oscarbc96.lola.core.RequestFailure
import io.github.oscarbc96.lola.core.ReviewView
import io.github.oscarbc96.lola.core.ScannedCode
import io.github.oscarbc96.lola.core.ServeView
import io.github.oscarbc96.lola.core.SessionView
import io.github.oscarbc96.lola.core.SoldOutView
import io.github.oscarbc96.lola.core.Split
import io.github.oscarbc96.lola.core.Staff
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.StationView
import io.github.oscarbc96.lola.core.Table
import io.github.oscarbc96.lola.core.TableKind
import io.github.oscarbc96.lola.core.TableView
import io.github.oscarbc96.lola.core.TablesView
import io.github.oscarbc96.lola.core.Topic
import io.github.oscarbc96.lola.core.UpdateDownload
import java.util.Locale
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Why something was not done, in words; `reason` when the server says no. */
internal data class Refused(
    val message: String,
    val reason: ErrorCode? = null,
    /** The connection ended before the answer: it may have been done. */
    val dropped: Boolean = false,
)

internal fun RequestFailure.refused(): Refused =
    Refused(message, (error as? RequestError.Server)?.reason, dropped = error is RequestError.Offline)

/**
 * The core as flows: every view is read again after a change. A flow holds
 * `null` until its first read.
 */
class LolaRepository(
    private val core: LolaCore,
    private val scope: CoroutineScope,
) : AutoCloseable {
    private val changes = MutableStateFlow(0L)
    private val answers = Answers(changes, { core.session() }, { it.answers.toLong() })

    init {
        useLocale()
        core.subscribe(
            object : CoreListener {
                // Called from the threads of the core: a state flow takes it from any.
                override fun onChanged(topic: Topic) = changed()
            },
        )
    }

    val connection: StateFlow<ConnectionView?> = view { connection() }
    /** The answers of the server. It holds pairing codes: never log it. */
    val session: StateFlow<SessionView?> = view { session() }
    val tables: StateFlow<TablesView?> = view { tables() }
    val serve: StateFlow<ServeView?> = view { serve() }
    val kitchen: StateFlow<StationView?> = view { station(Station.KITCHEN) }
    val bar: StateFlow<StationView?> = view { station(Station.BAR) }
    val soldOut: StateFlow<SoldOutView?> = view { soldOut() }
    val pending: StateFlow<PendingView?> = view { pending() }
    val adminArticles: StateFlow<List<Article>?> = view { adminArticles() }
    /** What each reviewed article holds, by article id, merged by the core. */
    val adminAllergens: StateFlow<Map<String, List<AllergenLevel>>?> = view { adminAllergens() }
    val adminTables: StateFlow<List<Table>?> = view { adminTables() }
    val adminStaff: StateFlow<List<Staff>?> = view { adminStaff() }
    val adminMenus: StateFlow<List<DailyMenu>?> = view { adminMenus() }
    val adminDevices: StateFlow<List<Device>?> = view { adminDevices() }
    val adminReplacedMenus: StateFlow<List<DailyMenu>?> = view { adminReplacedMenus() }
    val adminCategoryColours: StateFlow<Map<String, UByte>?> = view { adminCategoryColours() }

    fun table(id: String): StateFlow<TableView?> = view { table(id) }

    fun menu(table: String): StateFlow<MenuView?> = view { menu(table) }

    fun draft(table: String): StateFlow<DraftView?> = view { draft(table) }

    fun review(table: String): StateFlow<ReviewView?> = view { review(table) }

    fun bill(sitting: String): StateFlow<BillView?> = view { bill(sitting) }

    // One at a time and in order: a tap on "send" never overtakes the taps before it.
    private val acts = Dispatchers.IO.limitedParallelism(1)

    suspend fun act(action: Action): ActResult = withContext(acts) { core.act(action) }

    /** Does what a tap asks, even if its screen is left right away. */
    fun tap(action: Action) {
        scope.launch(acts) { core.act(action) }
    }

    /**
     * Puts a dish on the menu of the person at [person], or takes it off. The order
     * is read again here: quick taps must not start a second person.
     */
    fun menuDish(table: String, person: Int, add: Action.DraftAddMenuDish) {
        scope.launch(acts) {
            val lines = core.draft(table)?.lines.orEmpty()
            val head = lines.mapNotNull { it.menu }.distinct().getOrNull(person)
            val there = lines.find { head != null && it.menu == head && it.article == add.article }
            core.act(
                if (there != null) Action.DraftRemove(table, there.unit) else add.copy(person = head),
            )
        }
    }

    fun search(table: String, query: String): Flow<List<ArticleTile>> =
        changes.map { core.search(table, query) }.flowOn(Dispatchers.IO)

    fun parseMoney(text: String): Long? = core.parseMoney(text)

    /** The equal parts of a bill, with `typed` what the people field holds. */
    fun equalSplit(sitting: String, typed: String?): EqualSplit? = core.equalSplit(sitting, typed)

    /** What a payment made now would charge, if it can be made. */
    fun quote(sitting: String, split: Split): Long? = core.quote(sitting, split)

    /**
     * Does what only the server answers and waits for it. Gives back why not,
     * in words, or `null` when it is done. Never log the action: it may hold a PIN.
     */
    suspend fun ask(action: Action): String? = request(action)?.message

    /** [ask], with the reason of the server too. */
    internal suspend fun request(action: Action): Refused? = withContext(Dispatchers.IO) {
        var refusal: Refusal? = null
        val answer = answers.ask {
            val result = core.act(action)
            refusal = (result as? ActResult.Refused)?.refusal
            result is ActResult.Requested
        }
        refusal?.let { Refused(text(refusalText(it))) }
            ?: answer?.error?.refused()
    }

    /** What a scanned QR says. Throws `PairingException`. It holds the wifi password: never log it. */
    fun readQr(qr: String): ScannedCode = core.readQr(qr)

    suspend fun server(): LinkedServer? = withContext(Dispatchers.IO) { core.server() }

    /** Follows the linked server to another address. Throws `PairingException`. */
    suspend fun moveTo(address: String) = withContext(Dispatchers.IO) { core.moveTo(address) }

    /** Tries to connect now instead of waiting. */
    suspend fun reconnect() = withContext(Dispatchers.IO) { core.reconnect() }

    /** The app the server offers, saved whole in the private files. */
    suspend fun downloadUpdate(): UpdateDownload = withContext(Dispatchers.IO) { core.downloadUpdate() }

    /** Throws `PairingException`. */
    suspend fun pair(qr: String, name: String) = withContext(Dispatchers.IO) { core.pair(qr, name) }

    /** Throws `PairingException`. */
    suspend fun pairTyped(address: String, code: String, name: String) =
        withContext(Dispatchers.IO) { core.pairTyped(address, code, name) }

    /** Follows the language of the phone; the views are read again with it. */
    fun useLocale() {
        core.setLocale(Locale.getDefault().toLanguageTag())
        changed()
    }

    fun text(id: String, vararg args: Pair<String, String>): String = core.localize(id, args.toMap())

    fun money(cents: Long): String = core.money(cents)

    /** Why the core would not take an action, in words. */
    internal fun refusal(refusal: Refusal): String = text(refusalText(refusal))

    fun newId(): String = core.newId()

    /** The next table of a zone, with a number nobody has. */
    fun newTable(kind: TableKind, bar: String): Table = core.newTable(kind, bar)

    fun ago(at: Long): String = core.ago(at)

    /** The time of the server now: the clock of the device, corrected. */
    fun serverNow(): Long = core.serverNow()

    /** Blocks: not for the thread of the screen. */
    fun deviceId(): String? = core.deviceId()

    /** Reads the views again: what counts minutes changes with no event. */
    fun refresh() = changed()

    /** For the tests, which need what the screens do not. */
    internal fun core(): LolaCore = core

    override fun close() = core.close()

    private fun changed() = changes.update { it + 1 }

    private fun <T> view(load: LolaCore.() -> T): StateFlow<T?> =
        changes
            .map<Long, T?> { core.load() }
            .flowOn(Dispatchers.IO)
            .stateIn(scope, SharingStarted.WhileSubscribed(), null)
}

internal fun refusalText(refusal: Refusal): String = when (refusal) {
    is Refusal.Offline, is Refusal.NotPaired -> "refused-offline"
    is Refusal.QueueNotEmpty -> "refused-queue"
    is Refusal.NotAllowed -> "error-forbidden"
    else -> "refused-other"
}
