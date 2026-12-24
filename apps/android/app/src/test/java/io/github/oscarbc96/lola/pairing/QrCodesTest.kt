package io.github.oscarbc96.lola.pairing

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class QrCodesTest {
    private val text = "lola:1:{\"wifi_name\":\"Demo · Terrassa\",\"server\":\"192.0.2.7:7420\"}"

    @Test
    fun whatIsDrawnIsRead() {
        val picture = drawn(qrModules(text), inverted = false)
        assertEquals(text, readQr(picture.bytes, picture.side, picture.side, picture.side))
    }

    @Test
    fun aQrInADarkTerminalIsReadToo() {
        val picture = drawn(qrModules(text), inverted = true)
        assertEquals(text, readQr(picture.bytes, picture.side, picture.side, picture.side))
    }

    @Test
    fun aRowOfTheCameraMayBeLongerThanThePicture() {
        val picture = drawn(qrModules(text), inverted = false)
        val stride = picture.side + 24
        val padded = ByteArray(stride * picture.side)
        repeat(picture.side) { row ->
            picture.bytes.copyInto(padded, row * stride, row * picture.side, (row + 1) * picture.side)
        }
        assertEquals(text, readQr(padded, stride, picture.side, picture.side))
    }

    @Test
    fun aPictureWithoutQrIsNothing() {
        assertNull(readQr(ByteArray(200 * 200) { 90 }, 200, 200, 200))
    }

    private class Picture(val bytes: ByteArray, val side: Int)

    private fun drawn(modules: QrModules, inverted: Boolean): Picture {
        val scale = 5
        val quiet = 4
        val side = (modules.size + 2 * quiet) * scale
        val bytes = ByteArray(side * side) { at ->
            val x = at % side / scale - quiet
            val y = at / side / scale - quiet
            val inside = x in 0 until modules.size && y in 0 until modules.size
            val dark = inside && modules.dark(x, y)
            if (dark != inverted) 20 else 230.toByte()
        }
        return Picture(bytes, side)
    }
}
