package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.Refused
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.Refusal
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test

class AdminWritesTest {
    private val asked = mutableListOf<Action>()
    private var session: Refused? = null
    private var answer: ActResult = ActResult.Done
    private val writes = AdminWrites(
        { asked += it; session },
        { asked += it; answer },
        { "refused" },
    )

    @Test
    fun anOpenSessionWritesInOrder() = runBlocking {
        val written = writes.write(Action.RemoveArticle("a"), Action.RemoveArticle("b"))
        assertEquals(Written.Done, written)
        assertEquals(listOf(Action.ListDevices, Action.RemoveArticle("a"), Action.RemoveArticle("b")), asked)
    }

    @Test
    fun anEndedSessionWritesNothingAndAsksForThePin() = runBlocking {
        session = Refused("Enter the PIN again.", ErrorCode.NO_ADMIN_SESSION)
        assertEquals(Written.NeedsPin, writes.write(Action.RemoveArticle("a")))
        assertEquals(listOf<Action>(Action.ListDevices), asked)
    }

    @Test
    fun withoutTheServerNothingIsWritten() = runBlocking {
        session = Refused("No server.")
        assertEquals(Written.No("No server."), writes.write(Action.RemoveArticle("a")))
        assertEquals(listOf<Action>(Action.ListDevices), asked)
    }

    @Test
    fun aRefusedWriteStopsTheRest() = runBlocking {
        answer = ActResult.Refused(Refusal.Offline)
        assertEquals(Written.No("refused"), writes.write(Action.RemoveArticle("a"), Action.RemoveArticle("b")))
        assertEquals(listOf(Action.ListDevices, Action.RemoveArticle("a")), asked)
    }
}
