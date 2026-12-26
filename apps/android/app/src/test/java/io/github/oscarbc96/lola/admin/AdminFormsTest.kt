package io.github.oscarbc96.lola.admin

import io.github.oscarbc96.lola.core.Action
import io.github.oscarbc96.lola.core.DailyMenu
import io.github.oscarbc96.lola.core.MenuCourse
import io.github.oscarbc96.lola.core.MenuDish
import io.github.oscarbc96.lola.core.Staff
import io.github.oscarbc96.lola.core.Table
import io.github.oscarbc96.lola.core.TableKind
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test

class AdminFormsTest {
    private val tables = listOf(
        Table("a", "1", TableKind.INSIDE, 1u),
        Table("b", "2", TableKind.INSIDE, 2u),
        Table("c", "T1", TableKind.TERRACE, 3u),
    )

    @Test
    fun theLastTableOfAZoneLeavesFirst() {
        assertEquals("b", lastTable(tables, TableKind.INSIDE)?.id)
        assertNull(lastTable(tables, TableKind.BAR))
    }

    private val menu = DailyMenu("m", "Menu", 1550, 1050, 500, listOf(MenuDish("x", MenuCourse.MAIN, 300)))

    @Test
    fun aMenuComesBackAsItWas() {
        val draft = MenuDraft.from(menu, ',')
        assertEquals("15,50", draft.full)
        assertEquals("3,00", draft.dishes.single().supplement)
        assertEquals(menu, draft.toMenu("Menu"))
    }

    @Test
    fun aMenuNeedsItsPricesAndNoNegativeSupplement() {
        val draft = MenuDraft.from(menu, ',')
        assertFalse(draft.copy(full = "").valid)
        assertFalse(draft.copy(dishes = listOf(draft.dishes.single().copy(supplement = "-1"))).valid)
    }

    @Test
    fun aWaiterIsSavedWithOnlyWhatChanged() {
        val stored = Staff("s", "Marta")
        assertEquals(listOf(Action.SetStaffPin("s", "4321")), StaffDraft("s", "Marta", "4321").writes(stored))
        assertEquals(listOf(Action.UpsertStaff(Staff("s", "Pau"))), StaffDraft("s", "Pau ").writes(stored))
        assertEquals(emptyList<Action>(), StaffDraft("s", "Marta").writes(stored))
        assertEquals(
            listOf(Action.UpsertStaff(Staff("n", "Nil")), Action.SetStaffPin("n", "1234")),
            StaffDraft("n", "Nil", "1234").writes(null),
        )
    }

    @Test
    fun aWaiterNeedsANameAndAPinOfFourToEightDigits() {
        assertNull(StaffDraft("n", " ", "1234").writes(null))
        assertNull(StaffDraft("n", "Nil").writes(null))
        assertNull(StaffDraft("n", "Nil", "123").writes(null))
        assertNull(StaffDraft("n", "Nil", "123456789").writes(null))
        assertNull(StaffDraft("s", "Nil", "12a4").writes(Staff("s", "Nil")))
    }

    @Test
    fun theAdministrationPinIsTypedTwice() {
        assertNull(AdminPinDraft("4321", "4321").problem)
        assertEquals(Action.SetAdminPin("4321"), AdminPinDraft("4321", "4321").write())
        assertEquals("admin-pin-mismatch", AdminPinDraft("4321", "4322").problem)
        assertNull(AdminPinDraft("4321", "4322").write())
    }

    @Test
    fun anAdministrationPinIsFourToEightDigits() {
        listOf("", "123", "123456789", "12a4").forEach {
            assertEquals("error-invalid-pin", AdminPinDraft(it, it).problem)
            assertNull(AdminPinDraft(it, it).write())
        }
        assertNull(AdminPinDraft("12345678", "12345678").problem)
    }
}
