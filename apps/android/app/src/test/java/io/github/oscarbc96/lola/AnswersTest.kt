package io.github.oscarbc96.lola

import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.yield
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.Timeout

class AnswersTest {
    @get:Rule
    val timeout: Timeout = Timeout.seconds(30)

    /** What the server has answered so far, and why the last one did not go well. */
    private data class Session(val answers: Long = 0, val error: String? = null)

    private val session = MutableStateFlow(Session())
    private val sent = mutableListOf<String>()
    private val answers = Answers(session, { session.value }, Session::answers)

    private suspend fun ask(what: String) = answers.ask { sent.add(what) }

    private fun answer(error: String?) = session.update { Session(it.answers + 1, error) }

    private suspend fun settle() = repeat(5) { yield() }

    @Test
    fun twoRequestsAtOnceEachGetTheirOwnAnswer() = runBlocking {
        val first = async { ask("first") }
        val second = async { ask("second") }
        settle()
        assertEquals("one at a time", listOf("first"), sent)

        answer("first answer")
        settle()
        assertEquals("first answer", first.await()?.error)
        answer("second answer")
        assertEquals("second answer", second.await()?.error)
    }

    @Test
    fun aCancelledRequestDoesNotGiveItsAnswerToTheNext() = runBlocking {
        val first = launch { ask("first") }
        settle()
        first.cancelAndJoin()
        val second = async { ask("second") }
        settle()
        assertEquals(listOf("first", "second"), sent)

        answer("first answer")
        settle()
        assertFalse("that one was not its own", second.isCompleted)
        answer(null)
        assertNull(second.await()?.error)
    }

    @Test
    fun whatIsNotSentIsNotWaitedFor() = runBlocking {
        assertNull(answers.ask { false })
        val next = async { ask("next") }
        settle()
        answer(null)
        assertEquals(1L, next.await()?.answers)
    }
}
