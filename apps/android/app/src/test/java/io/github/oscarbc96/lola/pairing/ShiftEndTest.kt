package io.github.oscarbc96.lola.pairing

import io.github.oscarbc96.lola.core.ConnectionView
import io.github.oscarbc96.lola.core.LinkState
import io.github.oscarbc96.lola.core.Role
import org.junit.Assert.assertEquals
import org.junit.Test

private fun connection(link: LinkState = LinkState.ONLINE, sending: UInt = 0u, unsent: UInt = 0u, drafts: UInt = 0u) =
    ConnectionView(
        link = link,
        role = Role.WAITER,
        staff = "s",
        staffName = "Demo",
        unsent = unsent,
        sending = sending,
        drafts = drafts,
        kitchenConnected = true,
        barConnected = true,
        problems = emptyList(),
        update = null,
        banner = null,
    )

class ShiftEndTest {
    @Test
    fun withNothingLeftItEndsTheShift() {
        assertEquals(ShiftEnd(listOf(Said("shift-end-text")), ends = true), shiftEnd(connection()))
    }

    @Test
    fun whatWaitsToBeSentIsSaidAndTheShiftCanEnd() {
        assertEquals(
            ShiftEnd(listOf(Said("shift-end-waiting", 2u), Said("shift-end-text")), ends = true),
            shiftEnd(connection(sending = 2u)),
        )
    }

    @Test
    fun aHalfWrittenOrderKeepsTheShift() {
        assertEquals(
            ShiftEnd(listOf(Said("shift-end-drafts", 2u)), ends = false),
            shiftEnd(connection(drafts = 2u)),
        )
    }

    @Test
    fun withoutConnectionItSaysThatNoShiftCanStart() {
        assertEquals(
            ShiftEnd(
                listOf(Said("shift-end-waiting", 1u), Said("shift-end-offline"), Said("shift-end-text")),
                ends = true,
            ),
            shiftEnd(connection(LinkState.OFFLINE, unsent = 1u)),
        )
    }
}
