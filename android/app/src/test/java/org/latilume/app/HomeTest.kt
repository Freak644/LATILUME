package org.latilume.app

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class HomeTest {
    @Test fun ftpRejectsLowMemoryAndOutOfRangeLimits() {
        assertFalse(ftpMemoryAvailable(true, 50_000_000, 1))
        assertFalse(ftpMemoryAvailable(false, 10_000_000, 8))
        assertFalse(ftpMemoryAvailable(false, 100_000_000, 17))
        assertEquals(true, ftpMemoryAvailable(false, 30_000_000, 8))
    }

    @Test fun networkEstimateRequiresPositiveSignal() {
        assertEquals("Unknown", linkEstimate(null))
        assertEquals("Unknown", linkEstimate(0))
        assertEquals("Unknown", linkEstimate(-1))
        assertEquals("12.5 Mbps downstream", linkEstimate(12500))
    }

    @Test fun countdownStaysStableBetweenAnnouncements() {
        assertEquals(120, countdownUpperBound(120))
        assertEquals(120, countdownUpperBound(116))
        assertEquals(115, countdownUpperBound(115))
        assertEquals(5, countdownUpperBound(1))
        assertEquals(0, countdownUpperBound(0))
    }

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
