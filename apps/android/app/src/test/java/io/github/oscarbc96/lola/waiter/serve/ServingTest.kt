package io.github.oscarbc96.lola.waiter.serve

import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.Refusal
import io.github.oscarbc96.lola.core.ServeItem
import io.github.oscarbc96.lola.core.ServeView
import io.github.oscarbc96.lola.core.Station
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ServingTest {
    private val soup = item("soup")
    private val bread = item("bread")
    private val view = MutableStateFlow<ServeView?>(ServeView(listOf(soup, bread)))
    private val sent = mutableListOf<Action>()
    private var answer: ActResult = ActResult.Done

    /** One for each dish taken: completing it ends its five seconds. */
    private val waits = mutableListOf<CompletableDeferred<Unit>>()
    private val serving = Servings(CoroutineScope(Dispatchers.Unconfined)) {
        CompletableDeferred<Unit>().also { waits += it }.await()
    }

    private fun item(unit: String) = ServeItem(
        sitting = "sitting",
        table = "table",
        tableName = "1",
        unit = unit,
        name = unit,
        station = Station.KITCHEN,
        outAt = null,
    )

    private fun serve(item: ServeItem) =
        Taken("1", listOf(item)).also { taken ->
            serving.serve({ sent += it; answer }, view, taken)
        }

    private fun shown() = serving.state.value.left(view.value!!.items)

    @Test
    fun aServedDishStaysHiddenWhileTheViewStillHasIt() {
        serve(soup)
        assertEquals(listOf(bread), shown())
        waits[0].complete(Unit)
        assertEquals(listOf<Action>(Action.MarkServed("sitting", "soup")), sent)
        assertEquals(listOf(bread), shown())
    }

    @Test
    fun aDishTheViewDroppedIsForgotten() {
        serve(soup)
        waits[0].complete(Unit)
        view.value = ServeView(listOf(bread))
        assertEquals(ServingState(), serving.state.value)
        // Put back to be served elsewhere: it shows again.
        view.value = ServeView(listOf(soup, bread))
        assertEquals(listOf(soup, bread), shown())
    }

    @Test
    fun aRefusedDishComesBack() {
        answer = ActResult.Refused(Refusal.Offline)
        serve(soup)
        waits[0].complete(Unit)
        assertEquals(listOf(soup, bread), shown())
        assertEquals(ServingState(), serving.state.value)
    }

    @Test
    fun undoBringsItBackAndSendsNothing() {
        val taken = serve(soup)
        assertEquals(taken, serving.state.value.undo)
        serving.undo(taken)
        waits[0].complete(Unit)
        assertEquals(listOf(soup, bread), shown())
        assertEquals(emptyList<Action>(), sent)
    }

    @Test
    fun aSentDishHasNoUndo() {
        serve(soup)
        waits[0].complete(Unit)
        assertNull(serving.state.value.undo)
    }

    @Test
    fun aDishBeingSentHasNoUndo() {
        val answered = CompletableDeferred<ActResult>()
        serving.serve({ answered.await() }, view, Taken("1", listOf(soup)))
        waits[0].complete(Unit)
        assertNull(serving.state.value.undo)
        assertEquals(listOf(bread), shown())
    }

    @Test
    fun twoDishesOneAfterTheOther() {
        serve(soup)
        val second = serve(bread)
        waits[0].complete(Unit)
        assertEquals(second, serving.state.value.undo)
        assertEquals(emptyList<ServeItem>(), shown())
        view.value = ServeView(listOf(bread))
        assertEquals(emptyList<ServeItem>(), shown())
        waits[1].complete(Unit)
        assertEquals(emptyList<ServeItem>(), shown())
        view.value = ServeView(emptyList())
        assertEquals(ServingState(), serving.state.value)
    }
}
