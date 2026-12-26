package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.Refused
import io.github.oscarbc96.lola.refused
import io.github.oscarbc96.lola.core.ActResult
import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.ErrorCode
import io.github.oscarbc96.lola.core.Refusal
import io.github.oscarbc96.lola.core.RequestError
import io.github.oscarbc96.lola.core.RequestFailure
import io.github.oscarbc96.lola.core.Role
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AdminWritesTest {
    private val asked = mutableListOf<Action>()
    private val waited = mutableListOf<Action>()
    private var session: Refused? = null
    private var answer: ActResult = ActResult.Done
    private val writes = AdminWrites(
        {
            asked += it
            waited += it
            session
        },
        { asked += it; answer },
        { "refused" },
        { "unsure" },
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
    fun whatOnlyTheServerAnswersIsWaitedFor() = runBlocking {
        val pin = Action.SetStaffPin("s", "1234")
        assertEquals(Written.Done, writes.write(Action.RemoveArticle("a"), pin, Action.ListDevices))
        assertEquals(listOf(Action.ListDevices, Action.RemoveArticle("a"), pin, Action.ListDevices), asked)
        assertEquals(listOf(Action.ListDevices, pin, Action.ListDevices), waited)
    }

    @Test
    fun thePinEndsMidEditAndTheSameChangeGoesInAfterIt() = runBlocking {
        session = Refused("Enter the PIN again.", ErrorCode.NO_ADMIN_SESSION)
        assertEquals(Written.NeedsPin, writes.write(Action.RemoveArticle("a")))
        session = null
        asked.clear()
        assertEquals(Written.Done, writes.write(Action.RemoveArticle("a")))
        assertEquals(listOf(Action.ListDevices, Action.RemoveArticle("a")), asked)
    }

    @Test
    fun aRestartedServerAsksForThePinOnceItIsBack() = runBlocking {
        session = Refused("No server.")
        assertEquals(Written.No("No server."), writes.write(Action.RemoveArticle("a")))
        // The new process knows no session.
        session = Refused("Enter the PIN again.", ErrorCode.NO_ADMIN_SESSION)
        assertEquals(Written.NeedsPin, writes.write(Action.RemoveArticle("a")))
    }

    @Test
    fun aConnectionLostWhileSavingThePinSaysItMayHaveChanged() = runBlocking {
        val dropping = AdminWrites(
            { Refused("No server.", dropped = true).takeIf { _ -> it is Action.SetAdminPin } },
            { answer },
            { "refused" },
            { "unsure" },
        )
        assertEquals(Written.No("unsure"), dropping.write(Action.SetAdminPin("1234")))
    }

    @Test
    fun anAnswerCutByTheConnectionIsToldApart() {
        assertEquals(
            Refused("No server.", dropped = true),
            RequestFailure(error = RequestError.Offline, message = "No server.").refused(),
        )
    }

    @Test
    fun nothingIsWrittenBeforeALateAnswer() = runBlocking {
        val answered = CompletableDeferred<Refused?>()
        val late = AdminWrites({ answered.await() }, { asked += it; answer }, { "refused" }, { "unsure" })
        val writing = launch(start = CoroutineStart.UNDISPATCHED) { late.write(Action.RemoveArticle("a")) }
        assertEquals(emptyList<Action>(), asked)
        answered.complete(null)
        writing.join()
        assertEquals(listOf<Action>(Action.RemoveArticle("a")), asked)
    }

    @Test
    fun leavingBeforeTheAnswerWritesNothing() = runBlocking {
        val answered = CompletableDeferred<Refused?>()
        val late = AdminWrites({ answered.await() }, { asked += it; answer }, { "refused" }, { "unsure" })
        val writing = launch(start = CoroutineStart.UNDISPATCHED) { late.write(Action.RemoveArticle("a")) }
        writing.cancel()
        answered.complete(null)
        writing.join()
        assertEquals(emptyList<Action>(), asked)
    }

    @Test
    fun aRefusedWriteStopsTheRest() = runBlocking {
        answer = ActResult.Refused(Refusal.Offline)
        assertEquals(Written.No("refused"), writes.write(Action.RemoveArticle("a"), Action.RemoveArticle("b")))
        assertEquals(listOf(Action.ListDevices, Action.RemoveArticle("a")), asked)
    }

    @Test
    fun theNewAdministrationPinIsWaitedFor() = runBlocking {
        val pin = Action.SetAdminPin("4321")
        assertEquals(Written.Done, writes.write(pin))
        assertEquals(listOf(Action.ListDevices, pin), waited)
    }

    @Test
    fun theServerSaysWhetherTheHouseHasAPin() = runBlocking {
        session = Refused("No PIN.", ErrorCode.NO_PIN)
        assertEquals(true, writes.lacksPin())
        session = Refused("Wrong PIN.", ErrorCode.WRONG_PIN)
        assertEquals(false, writes.lacksPin())
        // Asked with no PIN: it never counts as a wrong try.
        assertEquals(List(2) { Action.ChangeRole(Role.ADMIN, null) }, asked)
    }

    @Test
    fun withoutAnAnswerNothingIsSaidAboutThePin() = runBlocking {
        session = Refused("No server.")
        assertNull(writes.lacksPin())
    }
}
