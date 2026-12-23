package io.github.oscarbc96.lola

import org.junit.Assert.assertEquals
import org.junit.Test

class CoreStatusTest {
    @Test
    fun aLoadedCoreShowsItsVersion() {
        assertEquals("Core 1.2.3", loadCoreStatus { "1.2.3" }.label())
    }

    @Test
    fun aMissingLibraryIsAFailureNotACrash() {
        assertEquals(CoreStatus.Failed, loadCoreStatus { throw UnsatisfiedLinkError("no lib") })
        assertEquals(CoreStatus.Failed, loadCoreStatus { throw IllegalStateException("broken") })
    }
}
