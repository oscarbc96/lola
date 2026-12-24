package io.github.oscarbc96.lola.pairing

import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.EncodeHintType
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.ByteMatrix
import com.google.zxing.qrcode.encoder.Encoder

private val READ = mapOf(
    DecodeHintType.TRY_HARDER to true,
    DecodeHintType.CHARACTER_SET to "UTF-8",
)

/**
 * The text of a QR in a grey picture, or `null`. It runs on the phone: there is
 * no internet, and no services of anybody else. `stride` is the length of a row
 * in `grey`, which may be longer than the picture.
 */
internal fun readQr(grey: ByteArray, stride: Int, width: Int, height: Int): String? {
    val picture = PlanarYUVLuminanceSource(grey, stride, height, 0, 0, width, height, false)
    return try {
        QRCodeReader().decode(BinaryBitmap(HybridBinarizer(picture)), READ).text
    } catch (_: ReaderException) {
        // A dark terminal shows it with light modules.
        try {
            QRCodeReader().decode(BinaryBitmap(HybridBinarizer(picture.invert())), READ).text
        } catch (_: ReaderException) {
            null
        }
    }
}

/** The squares of a QR, without the margin around it. */
internal class QrModules(private val matrix: ByteMatrix) {
    val size: Int get() = matrix.width

    fun dark(x: Int, y: Int): Boolean = matrix.get(x, y).toInt() == 1
}

internal fun qrModules(text: String): QrModules =
    QrModules(Encoder.encode(text, ErrorCorrectionLevel.L, mapOf(EncodeHintType.CHARACTER_SET to "UTF-8")).matrix)
