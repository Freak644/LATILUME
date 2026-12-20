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
