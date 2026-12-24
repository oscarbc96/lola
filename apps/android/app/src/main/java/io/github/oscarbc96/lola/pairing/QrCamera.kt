package io.github.oscarbc96.lola.pairing

import android.util.Size
import androidx.camera.core.ImageProxy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.view.CameraController
import androidx.camera.view.LifecycleCameraController
import androidx.camera.view.PreviewView
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.compose.LocalLifecycleOwner
import java.util.concurrent.Executors

/** Enough for the small squares of a printed code. */
private val PICTURE = ResolutionSelector.Builder()
    .setResolutionStrategy(
        ResolutionStrategy(
            Size(1280, 960),
            ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER,
        ),
    )
    .build()

/** The camera, reading every QR it sees. It needs the camera permission. */
@Composable
internal fun QrCamera(onText: (String) -> Unit, modifier: Modifier = Modifier) {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val found by rememberUpdatedState(onText)
    val controller = remember { LifecycleCameraController(context) }
    DisposableEffect(owner) {
        val reader = Executors.newSingleThreadExecutor()
        controller.setEnabledUseCases(CameraController.IMAGE_ANALYSIS)
        controller.imageAnalysisResolutionSelector = PICTURE
        // The same code is in front of the camera for many pictures: say it once.
        var last: String? = null
        controller.setImageAnalysisAnalyzer(reader) { image ->
            val text = image.use { it.qr() }
            if (text != null && text != last) {
                context.mainExecutor.execute { found(text) }
            }
            last = text ?: last
        }
        controller.bindToLifecycle(owner)
        onDispose {
            controller.clearImageAnalysisAnalyzer()
            controller.unbind()
            reader.shutdown()
        }
    }
    AndroidView(
        factory = {
            PreviewView(it).apply {
                // A texture stays inside the rounded corners.
                implementationMode = PreviewView.ImplementationMode.COMPATIBLE
                this.controller = controller
            }
        },
        modifier = modifier,
    )
}

/** Only the grey of the picture is needed. */
private fun ImageProxy.qr(): String? {
    val grey = planes[0]
    val bytes = ByteArray(grey.buffer.remaining()).also { grey.buffer.get(it) }
    // The last row may come without its padding.
    val whole = bytes.copyOf(grey.rowStride * height)
    return readQr(whole, grey.rowStride, width, height)
}
