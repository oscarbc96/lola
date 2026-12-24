package io.github.oscarbc96.lola

import android.util.Base64
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import io.github.oscarbc96.lola.core.LolaCore
import io.github.oscarbc96.lola.pairing.readQr
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith

/** The scanner against the QR that the server really prints in a terminal. */
@RunWith(AndroidJUnit4::class)
class ServerQrTest {
    @Test
    fun theScannerReadsTheQrOfTheTerminal() {
        val lines = decoded("lolaTerminal")
            .replace(Regex("\u001b\\[[0-9;]*m"), "")
            .lines()
            .filter { it.isNotEmpty() }
        val width = lines.maxOf { it.length } * SCALE
        val height = lines.size * 2 * SCALE
        val picture = ByteArray(width * height) { at ->
            val y = at / width / SCALE
            val dark = when (lines[y / 2].getOrElse(at % width / SCALE) { ' ' }) {
                '█' -> true
                '▀' -> y % 2 == 0
                '▄' -> y % 2 == 1
                else -> false
            }
            if (dark) 0 else 255.toByte()
        }
        val text = readQr(picture, width, width, height)
        assertEquals("the same text", decoded("lolaQr") == text, true)

        val files = InstrumentationRegistry.getInstrumentation().targetContext.filesDir
        LolaCore(File(files, "demo-reader").absolutePath).use {
            assertEquals("Demo", it.readQr(text!!).wifiName)
        }
    }

    private fun decoded(argument: String) =
        Base64.decode(DemoHouse.argument(argument), Base64.DEFAULT).toString(Charsets.UTF_8)

    private companion object {
        const val SCALE = 4
    }
}
