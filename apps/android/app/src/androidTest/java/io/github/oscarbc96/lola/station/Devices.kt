package io.github.oscarbc96.lola.station

import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.LolaApplication
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Allergen
import io.github.oscarbc96.lola.core.AllergenLevel
import io.github.oscarbc96.lola.core.Article
import io.github.oscarbc96.lola.core.Availability
import io.github.oscarbc96.lola.core.Course
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.core.Presence
import io.github.oscarbc96.lola.core.Release
import io.github.oscarbc96.lola.core.Role
import io.github.oscarbc96.lola.core.Station
import io.github.oscarbc96.lola.core.Table
import io.github.oscarbc96.lola.core.TableKind
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.ParcelFileDescriptor
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertFalse

private const val SERVER = "10.0.2.2:7420"

/** The demo house's waiter, invented for the tests. */
private const val STAFF = "00000000-0000-0000-0000-000000000001"
private const val PIN = "111213"

internal fun id(n: Int): String = "00000000-0000-0000-0000-%012x".format(n)

internal val CROQUETTES = id(101)
internal val STEAK = id(102)
internal val CAKE = id(103)
internal val BEER = id(104)
internal val BAR_TABLE = id(36)

/** Of the demo house: its fried egg holds eggs, the burger only traces. */
internal val BURGER = id(6)

internal fun eventually(what: String, check: () -> Boolean) {
    val start = System.currentTimeMillis()
    while (!check()) {
        check(System.currentTimeMillis() - start < 60_000) { "never: $what" }
        Thread.sleep(50)
    }
}

/**
 * The other devices of the house, in this process, and the app linked as a
 * station. One per process: it needs the `lolaCode` of an administration device.
 */
internal object Devices {
    private val app: LolaApplication
        get() = InstrumentationRegistry.getInstrumentation().targetContext.applicationContext as LolaApplication

    private val admin by lazy {
        val code = InstrumentationRegistry.getArguments().getString("lolaCode")!!
        core("admin").also { admin ->
            admin.pairTyped(SERVER, code, "Test admin")
            online(admin)
            admin.article(CROQUETTES, "Croquetes", Station.KITCHEN, Course.STARTERS)
            admin.article(STEAK, "Entrecot", Station.KITCHEN, Course.MAINS)
            admin.article(CAKE, "Pastís", Station.KITCHEN, Course.DESSERTS, listOf(Allergen.GLUTEN))
            admin.article(BEER, "Canya", Station.BAR, null)
            eventually("the menu is saved") { admin.connection().sending == 0u }
        }
    }

    private val bar by lazy {
        admin.ok(Action.UpsertTable(Table(BAR_TABLE, "Barra", TableKind.BAR, 36u)))
        eventually("the bar table is saved") { admin.connection().sending == 0u }
    }

    /** Puts `article` back on sale, and waits for the other devices to know. */
    fun onSale(article: String) = mark(article, Availability.Available)

    /** Marks `article` as sold out, and waits for the other devices to know. */
    fun soldOut(article: String) = mark(article, Availability.SoldOut)

    private fun mark(article: String, availability: Availability) {
        val waiter = waiter
        admin.ok(Action.SetSoldOut(article, availability))
        eventually("$article is $availability") {
            waiter.soldOut().items.single { it.article == article }.availability == availability
        }
    }

    /** The demo house has no bar table: most bar tests add it. */
    fun barTable() = bar

    val waiter: LolaCore by lazy {
        core("waiter").also { waiter ->
            waiter.pairTyped(SERVER, code(Role.WAITER), "Test waiter")
            online(waiter)
            waiter.request(Action.StartShift(STAFF, PIN))
            eventually("the menu is there") { waiter.soldOut().items.any { it.article == CAKE } }
        }
    }

    /** Links the app under test, the first time, and leaves it with `role`. */
    fun app(role: Role) {
        val repository = runBlocking { app.opened.await().getOrThrow().repository }
        val now = repository.connection.value?.role
        if (now == role) return
        runBlocking {
            val link = repository.core().connection().link
            if (link == LinkState.UNPAIRED) {
                repository.pairTyped(SERVER, code(role), "Test tablet")
            } else {
                eventually("nothing waits") { repository.core().connection().sending == 0u }
                repository.core().request(Action.ChangeRole(role, null))
            }
        }
        eventually("the app is $role") { repository.core().connection().role == role }
    }

    /** Finishes what other tests left in the kitchen, which the app has to be showing. */
    fun clearKitchen() = clear(Station.KITCHEN)

    /** Finishes what other tests left in the station the app is showing. */
    fun clear(station: Station) {
        val core = runBlocking { app.opened.await().getOrThrow().repository.core() }
        eventually("the $station has nothing left") {
            val view = core.station(station)
            view.alerts.forEach { core.act(Action.AcknowledgeNotice(it.notice)) }
            view.tickets.filter { it.finish.isNotEmpty() }
                .forEach { core.act(Action.Ready(it.sitting, it.finish)) }
            view.tickets.flatMap { it.cancelled }.forEach { core.act(Action.AcknowledgeNotice(it)) }
            view.alerts.isEmpty() && view.tickets.isEmpty()
        }
    }

    fun code(role: Role): String {
        admin.request(Action.CreatePairing(role))
        return admin.session().pairing!!.code
    }

    private fun core(name: String): LolaCore {
        val folder = File(app.filesDir, "test-$name").apply { mkdirs() }
        return LolaCore(folder.absolutePath).apply { setLocale("ca") }
    }

    private fun online(core: LolaCore) = eventually("online") { core.connection().link == LinkState.ONLINE }

    private fun LolaCore.article(
        id: String,
        name: String,
        station: Station,
        course: Course?,
        allergens: List<Allergen> = emptyList(),
    ) = ok(
        Action.UpsertArticle(
            Article(
                id, name, "Demo", 0u, 500, station, course, emptyList(), emptyList(), true,
                allergens.map { AllergenLevel(it, Presence.CONTAINS) },
                false,
            ),
        ),
    )
}

internal fun LolaCore.ok(action: Action) {
    val result = act(action)
    assertFalse("$action: $result", result is ActResult.Refused)
}

/** Something only the server answers: waits for the answer. */
internal fun LolaCore.request(action: Action) {
    val before = session().answers
    ok(action)
    eventually("an answer") { session().answers > before }
    check(session().error == null) { "${session().error}" }
}

/** Writes and sends an order, and waits for the server to have it. */
internal fun LolaCore.order(table: String, vararg articles: String, release: Release = Release.FIRST) {
    for (article in articles) ok(Action.DraftAdd(table, article, emptyList(), emptyList(), ""))
    ok(Action.SendDraft(table, release))
    eventually("the order is saved") { connection().sending == 0u }
}

/**
 * Cuts or restores the wifi of the device, the app and the test devices alike.
 * Mobile data goes off too, for good: the server is also reachable over it, and
 * the app would only blink. Returns once there is no network at all, or once the
 * wifi is joined again: what runs next would otherwise start without a network.
 */
internal fun network(on: Boolean) {
    val connectivity = InstrumentationRegistry.getInstrumentation().targetContext
        .getSystemService(ConnectivityManager::class.java)
    if (on) {
        shell("svc wifi enable")
        eventually("the wifi is back") {
            connectivity.getNetworkCapabilities(connectivity.activeNetwork)
                ?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true
        }
    } else {
        shell("svc data disable")
        shell("svc wifi disable")
        eventually("no network is left") { connectivity.activeNetwork == null }
    }
}

private fun shell(command: String) {
    val automation = InstrumentationRegistry.getInstrumentation().uiAutomation
    ParcelFileDescriptor.AutoCloseInputStream(automation.executeShellCommand(command))
        .use { it.readBytes() }
}
