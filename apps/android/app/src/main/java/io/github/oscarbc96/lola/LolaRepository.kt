package io.github.oscarbc96.lola

import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.BillView
import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.CoreListener
import io.github.oscarbc96.lola.core.DailyMenu
import io.github.oscarbc96.lola.core.Device
import io.github.oscarbc96.lola.core.DraftView
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.MenuView
import io.github.oscarbc96.lola.core.PendingView
import io.github.oscarbc96.lola.core.ReviewView
import io.github.oscarbc96.lola.core.ServeView
import io.github.oscarbc96.lola.core.SessionView
import io.github.oscarbc96.lola.core.SoldOutView
import io.github.oscarbc96.lola.core.Staff
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.StationView
import io.github.oscarbc96.lola.core.Table
import io.github.oscarbc96.lola.core.TableView
import io.github.oscarbc96.lola.core.TablesView
import io.github.oscarbc96.lola.core.Topic
import java.util.Locale
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.withContext

/**
 * The core as flows: every view is read again after a change. A flow holds
 * `null` until its first read.
 */
class LolaRepository(
    private val core: LolaCore,
    private val scope: CoroutineScope,
) : AutoCloseable {
    private val changes = MutableStateFlow(0L)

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
    val adminTables: StateFlow<List<Table>?> = view { adminTables() }
    val adminStaff: StateFlow<List<Staff>?> = view { adminStaff() }
    val adminMenus: StateFlow<List<DailyMenu>?> = view { adminMenus() }
    val adminDevices: StateFlow<List<Device>?> = view { adminDevices() }

    fun table(id: String): StateFlow<TableView?> = view { table(id) }

    fun menu(table: String): StateFlow<MenuView?> = view { menu(table) }

    fun draft(table: String): StateFlow<DraftView?> = view { draft(table) }

    fun review(table: String): StateFlow<ReviewView?> = view { review(table) }

    fun bill(sitting: String): StateFlow<BillView?> = view { bill(sitting) }

    suspend fun act(action: Action): ActResult = withContext(Dispatchers.IO) { core.act(action) }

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

    fun newId(): String = core.newId()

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
