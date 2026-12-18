package com.opendigicam.app.camera

import android.content.Context
import android.graphics.Bitmap
import android.util.Size
import androidx.camera.core.Camera
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageCapture
import androidx.camera.core.ImageCaptureException
import androidx.camera.core.ImageProxy
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.core.content.ContextCompat
import androidx.lifecycle.LifecycleOwner
import com.opendigicam.app.core.CoreBridge
import com.opendigicam.app.core.UiCameraFacing
import com.opendigicam.app.core.UiFlashMode
import com.opendigicam.app.core.UiPipelineConfig
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.io.File
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicReference

data class RawCapturedPhoto(
    val jpegBytes: ByteArray,
    val rotationDeg: Int,
    val mirrorX: Boolean,
)

/**
 * Pengendali CameraX real-time:
 * - Mengalirkan frame RGBA dari ImageAnalysis langsung ke Rust Core (`processPreviewFrame`)
 *   agar viewfinder 100% identik dengan hasil foto & video retro.
 * - Mendukung ImageCapture beresolusi penuh, kontrol Flash/Torch, Zoom, Exposure, dan Perekaman Video Retro.
 */
class CameraController(
    private val context: Context,
    private val coreBridge: CoreBridge,
) {
    private val analyzerExecutor: ExecutorService = Executors.newSingleThreadExecutor()
    private val activeConfig = AtomicReference(UiPipelineConfig())
    private val activeFacing = AtomicReference(UiCameraFacing.BACK)

    private var cameraProvider: ProcessCameraProvider? = null
    private var boundCamera: Camera? = null
    private var imageCapture: ImageCapture? = null

    @Volatile
    private var activeVideoSessionId: String? = null

    @Volatile
    private var activeVideoRecorder: RetroVideoRecorder? = null

    private val videoLock = Any()

    private val _previewBitmap = MutableStateFlow<Bitmap?>(null)
    val previewBitmap: StateFlow<Bitmap?> = _previewBitmap.asStateFlow()

    private val _zoomRange = MutableStateFlow(1f to 4f)
    val zoomRange: StateFlow<Pair<Float, Float>> = _zoomRange.asStateFlow()

    private val _exposureRange = MutableStateFlow(-4 to 4)
    val exposureRange: StateFlow<Pair<Int, Int>> = _exposureRange.asStateFlow()

    private val _hasFlash = MutableStateFlow(false)
    val hasFlash: StateFlow<Boolean> = _hasFlash.asStateFlow()

    private val _cameraError = MutableStateFlow<String?>(null)
    val cameraError: StateFlow<String?> = _cameraError.asStateFlow()

    fun updateConfig(config: UiPipelineConfig) {
        activeConfig.set(config)
    }

    fun bind(
        lifecycleOwner: LifecycleOwner,
        facing: UiCameraFacing,
        flashMode: UiFlashMode,
        zoomRatio: Float,
        exposureIndex: Int,
    ) {
        activeFacing.set(facing)
        val future = ProcessCameraProvider.getInstance(context)
        future.addListener({
            runCatching {
                val provider = future.get()
                cameraProvider = provider
                provider.unbindAll()

                val selector = if (facing == UiCameraFacing.FRONT) {
                    CameraSelector.DEFAULT_FRONT_CAMERA
                } else {
                    CameraSelector.DEFAULT_BACK_CAMERA
                }

                // Target 640x480 untuk ImageAnalysis agar latensi preview Rust tetap sangat responsif (>24fps)
                val analysisResolutionSelector = ResolutionSelector.Builder()
                    .setResolutionStrategy(
                        ResolutionStrategy(
                            Size(640, 480),
                            ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER
                        )
                    )
                    .build()

                val analysis = ImageAnalysis.Builder()
                    .setOutputImageFormat(ImageAnalysis.OUTPUT_IMAGE_FORMAT_RGBA_8888)
                    .setBackpressureStrategy(ImageAnalysis.STRATEGY_KEEP_ONLY_LATEST)
                    .setResolutionSelector(analysisResolutionSelector)
                    .build()

                analysis.setAnalyzer(analyzerExecutor) { proxy ->
                    handleAnalysisFrame(proxy)
                }

                val capture = ImageCapture.Builder()
                    .setCaptureMode(ImageCapture.CAPTURE_MODE_MINIMIZE_LATENCY)
                    .setFlashMode(mapCaptureFlashMode(flashMode))
                    .build()

                val camera = provider.bindToLifecycle(lifecycleOwner, selector, analysis, capture)
                boundCamera = camera
                imageCapture = capture
                _cameraError.value = null

                _hasFlash.value = camera.cameraInfo.hasFlashUnit()
                camera.cameraInfo.zoomState.value?.let { z ->
                    _zoomRange.value = z.minZoomRatio to z.maxZoomRatio
                }
                val expState = camera.cameraInfo.exposureState
                if (expState.isExposureCompensationSupported) {
                    _exposureRange.value =
                        expState.exposureCompensationRange.lower to expState.exposureCompensationRange.upper
                }

                setFlashMode(flashMode)
                setZoomRatio(zoomRatio)
                setExposureIndex(exposureIndex)
            }.onFailure { err ->
                _cameraError.value = "Gagal menginisialisasi kamera: ${err.localizedMessage ?: err.message}"
            }
        }, ContextCompat.getMainExecutor(context))
    }

    private fun handleAnalysisFrame(proxy: ImageProxy) {
        try {
            val width = proxy.width
            val height = proxy.height
            val rotation = proxy.imageInfo.rotationDegrees
            val timestampNs = proxy.imageInfo.timestamp
            val mirrorX = activeFacing.get() == UiCameraFacing.FRONT
            val rgbaBytes = extractTightRgbaBytes(proxy)
            val cfg = activeConfig.get()

            // 1. Render live viewfinder melalui Rust Core
            val previewBmp = coreBridge.processPreviewFrame(
                rgbaBytes = rgbaBytes,
                srcWidth = width,
                srcHeight = height,
                rotationDeg = rotation,
                mirrorX = mirrorX,
                config = cfg,
            )
            _previewBitmap.value = previewBmp

            // 2. Jika perekaman video retro aktif, kirim frame ke sesi Rust -> MediaCodec
            val sessionId = activeVideoSessionId
            if (sessionId != null) {
                val frameResult = coreBridge.processVideoFrame(
                    sessionId = sessionId,
                    rgbaBytes = rgbaBytes,
                    srcWidth = width,
                    srcHeight = height,
                    rotationDeg = rotation,
                    mirrorX = mirrorX,
                    timestampNs = timestampNs,
                )
                val videoBmp = frameResult.bitmap
                if (frameResult.shouldEncode && videoBmp != null) {
                    synchronized(videoLock) {
                        var recorder = activeVideoRecorder
                        if (recorder == null && activeVideoSessionId == sessionId) {
                            val tempFile = File(context.cacheDir, "odc_rec_${System.currentTimeMillis()}.mp4")
                            recorder = RetroVideoRecorder(
                                context = context,
                                outputFile = tempFile,
                                width = frameResult.width,
                                height = frameResult.height,
                                targetFps = cfg.video.targetFps,
                                bitrateKbps = cfg.video.bitrateKbps,
                                recordAudio = cfg.video.recordAudio,
                            )
                            activeVideoRecorder = recorder
                        }
                        recorder?.encodeFrame(videoBmp)
                    }
                    videoBmp.recycle()
                }
            }
        } catch (_: Exception) {
            // Abaikan error per-frame tunggal agar stream viewfinder tidak berhenti
        } finally {
            proxy.close()
        }
    }

    fun startVideoRecording(config: UiPipelineConfig): String {
        val sessionId = coreBridge.startVideoSession(config)
        synchronized(videoLock) {
            activeVideoRecorder = null
            activeVideoSessionId = sessionId
        }
        return sessionId
    }

    fun stopVideoRecording(): Pair<String, File?>? {
        val sessionId: String
        val recorder: RetroVideoRecorder?
        synchronized(videoLock) {
            sessionId = activeVideoSessionId ?: return null
            activeVideoSessionId = null
            recorder = activeVideoRecorder
            activeVideoRecorder = null
        }
        val recordedFile = recorder?.finish()
        return sessionId to recordedFile
    }

    fun captureRawPhoto(
        onCaptured: (RawCapturedPhoto) -> Unit,
        onError: (String) -> Unit,
    ) {
        val capture = imageCapture
        if (capture == null) {
            onError("Kamera belum siap untuk mengambil foto.")
            return
        }
        val mirrorX = activeFacing.get() == UiCameraFacing.FRONT
        capture.takePicture(
            analyzerExecutor,
            object : ImageCapture.OnImageCapturedCallback() {
                override fun onCaptureSuccess(image: ImageProxy) {
                    try {
                        val buffer = image.planes[0].buffer
                        val bytes = ByteArray(buffer.remaining())
                        buffer.get(bytes)
                        val rotation = image.imageInfo.rotationDegrees
                        onCaptured(
                            RawCapturedPhoto(
                                jpegBytes = bytes,
                                rotationDeg = rotation,
                                mirrorX = mirrorX,
                            )
                        )
                    } catch (err: Exception) {
                        onError("Gagal membaca hasil kamera: ${err.localizedMessage ?: err.message}")
                    } finally {
                        image.close()
                    }
                }

                override fun onError(exception: ImageCaptureException) {
                    onError("Pengambilan foto gagal: ${exception.localizedMessage ?: exception.message}")
                }
            }
        )
    }

    fun setFlashMode(mode: UiFlashMode) {
        imageCapture?.flashMode = mapCaptureFlashMode(mode)
        boundCamera?.cameraControl?.enableTorch(mode == UiFlashMode.TORCH)
    }

    fun setZoomRatio(ratio: Float) {
        val (minZ, maxZ) = _zoomRange.value
        boundCamera?.cameraControl?.setZoomRatio(ratio.coerceIn(minZ, maxZ))
    }

    fun setExposureIndex(index: Int) {
        val (minE, maxE) = _exposureRange.value
        boundCamera?.cameraControl?.setExposureCompensationIndex(index.coerceIn(minE, maxE))
    }

    fun unbind() {
        runCatching { cameraProvider?.unbindAll() }
    }

    fun shutdown() {
        unbind()
        analyzerExecutor.shutdown()
    }

    private fun mapCaptureFlashMode(mode: UiFlashMode): Int = when (mode) {
        UiFlashMode.OFF, UiFlashMode.TORCH -> ImageCapture.FLASH_MODE_OFF
        UiFlashMode.ON -> ImageCapture.FLASH_MODE_ON
        UiFlashMode.AUTO -> ImageCapture.FLASH_MODE_AUTO
    }

    companion object {
        /**
         * Menyalin buffer RGBA dari ImageProxy sambil membuang padding `rowStride` perangkat
         * sehingga hasil selalu tepat `width * height * 4` byte tanpa distorsi miring.
         */
        fun extractTightRgbaBytes(proxy: ImageProxy): ByteArray {
            val plane = proxy.planes[0]
            val buffer = plane.buffer
            buffer.rewind()
            val width = proxy.width
            val height = proxy.height
            val rowStride = plane.rowStride
            val rowBytes = width * 4

            if (rowStride == rowBytes) {
                val tight = ByteArray(rowBytes * height)
                buffer.get(tight)
                return tight
            }

            val tight = ByteArray(rowBytes * height)
            val rowTemp = ByteArray(rowStride)
            for (row in 0 until height) {
                val remaining = buffer.remaining()
                val toRead = minOf(rowStride, remaining)
                buffer.get(rowTemp, 0, toRead)
                System.arraycopy(rowTemp, 0, tight, row * rowBytes, minOf(rowBytes, toRead))
            }
            return tight
        }
    }
}
