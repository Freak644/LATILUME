package org.latilume.app

import kotlin.math.roundToInt

data class Space(val available: Long, val total: Long) {
    val percent: Int get() = (100.0 * available / total).roundToInt()
}

fun capacity(read: () -> Space): Space? = try {
    read().takeIf { it.total > 0 && it.available in 0..it.total }
} catch (_: RuntimeException) {
    null
}

fun deviceName(allowed: Boolean, read: () -> String?): String {
    val name = if (allowed) {
        try {
            read()?.trim()?.takeIf { it.isNotEmpty() }
        } catch (_: SecurityException) {
            null
        }
    } else null
    return name ?: "This phone"
}

// Keep accessibility text stable between five-second milestones. The LAN
// engine enforces the real deadline independently of this display value.
fun countdownUpperBound(seconds: Int): Int =
    if (seconds <= 0) 0 else ((seconds + 4) / 5) * 5

fun linkEstimate(kbps: Int?): String =
    if (kbps != null && kbps > 0) "${kbps / 1000.0} Mbps downstream" else "Unknown"
