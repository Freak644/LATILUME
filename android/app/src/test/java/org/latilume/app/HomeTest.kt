package org.latilume.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class HomeTest {
    @Test fun privateByDefault() {
        var read = false
        val name = deviceName(false) { read = true; "Fixture" }
        assertFalse(read)
        assertEquals("This phone", name)
        assertEquals("Fixture", deviceName(true) { "Fixture" })
    }

    @Test fun deniedAndMissingReadingsStayLocal() {
        assertEquals("This phone", deviceName(true) { throw SecurityException() })
        assertEquals("This phone", deviceName(true) { " " })
        assertEquals(null, capacity { throw SecurityException() })
        assertEquals(null, capacity { Space(1, 0) })
        assertEquals(null, capacity { Space(3, 2) })
        assertEquals(null, capacity { Space(-1, 2) })
        assertEquals(0, capacity { Space(0, 20) }?.percent)
        assertEquals(75, capacity { Space(3, 4) }?.percent)
    }
}
