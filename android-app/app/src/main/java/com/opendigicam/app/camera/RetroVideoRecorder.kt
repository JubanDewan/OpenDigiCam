package com.opendigicam.app.camera

import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Paint
import android.graphics.Rect
import android.media.AudioFormat
import android.media.AudioRecord
import android.media.MediaCodec
import android.media.MediaCodecInfo
import android.media.MediaFormat
import android.media.MediaMuxer
import android.media.MediaRecorder
import android.view.Surface
import androidx.core.content.ContextCompat
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Perekam video retro berbasis hardware Android MediaCodec (H.264) + MediaMuxer (.mp4)
 * dengan opsional perekaman audio AAC-LC. Setiap frame yang masuk sudah diproses efek retro oleh Rust Core.
 */
class RetroVideoRecorder(
    private val context: Context,
    private val outputFile: File,
    private val width: Int,
    private val height: Int,
    private val targetFps: Int,
    private val bitrateKbps: Int,
    private val recordAudio: Boolean,
) {
    private val videoEncoder: MediaCodec
    private val inputSurface: Surface
    private val muxer: MediaMuxer
    private val muxerLock = Any()

    private var audioEncoder: MediaCodec? = null
    private var audioRecord: AudioRecord? = null
    private var audioThread: Thread? = null

    private var videoTrackIndex = -1
    private var audioTrackIndex = -1
    private var firstVideoPtsUs: Long = -1L
    private var lastVideoPtsUs: Long = 0L
    private var muxerStarted = false
    private val audioEnabled: Boolean
    private val running = AtomicBoolean(true)
    private val paint = Paint(Paint.FILTER_BITMAP_FLAG)

    init {
        val evenW = (width and 1.inv()).coerceAtLeast(128)
        val evenH = (height and 1.inv()).coerceAtLeast(128)
        val fps = targetFps.coerceIn(4, 60)

        val videoFormat = MediaFormat.createVideoFormat(MediaFormat.MIMETYPE_VIDEO_AVC, evenW, evenH).apply {
            setInteger(
                MediaFormat.KEY_COLOR_FORMAT,
                MediaCodecInfo.CodecCapabilities.COLOR_FormatSurface
            )
            setInteger(MediaFormat.KEY_BIT_RATE, bitrateKbps.coerceIn(200, 12_000) * 1000)
            setInteger(MediaFormat.KEY_FRAME_RATE, fps)
            setInteger(MediaFormat.KEY_I_FRAME_INTERVAL, 1)
        }

        videoEncoder = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_VIDEO_AVC)
        videoEncoder.configure(videoFormat, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        inputSurface = videoEncoder.createInputSurface()
        videoEncoder.start()

        muxer = MediaMuxer(outputFile.absolutePath, MediaMuxer.OutputFormat.MUXER_OUTPUT_MPEG_4)

        val hasAudioPerm = ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.RECORD_AUDIO
        ) == PackageManager.PERMISSION_GRANTED
        audioEnabled = recordAudio && hasAudioPerm

        if (audioEnabled) {
            setupAudioPipeline()
        }
    }

    private fun setupAudioPipeline() {
        val sampleRate = 44_100
        val channelConfig = AudioFormat.CHANNEL_IN_MONO
        val encoding = AudioFormat.ENCODING_PCM_16BIT
        val minBuf = AudioRecord.getMinBufferSize(sampleRate, channelConfig, encoding)
            .coerceAtLeast(4096)

        val format = MediaFormat.createAudioFormat(MediaFormat.MIMETYPE_AUDIO_AAC, sampleRate, 1).apply {
            setInteger(MediaFormat.KEY_AAC_PROFILE, MediaCodecInfo.CodecProfileLevel.AACObjectLC)
            setInteger(MediaFormat.KEY_BIT_RATE, 96_000)
            setInteger(MediaFormat.KEY_MAX_INPUT_SIZE, minBuf * 2)
        }

        val encoder = MediaCodec.createEncoderByType(MediaFormat.MIMETYPE_AUDIO_AAC)
        encoder.configure(format, null, null, MediaCodec.CONFIGURE_FLAG_ENCODE)
        encoder.start()
        audioEncoder = encoder

        @Suppress("MissingPermission")
        val recorder = AudioRecord(
            MediaRecorder.AudioSource.MIC,
            sampleRate,
            channelConfig,
            encoding,
            minBuf * 2
        )
        if (recorder.state == AudioRecord.STATE_INITIALIZED) {
            audioRecord = recorder
            recorder.startRecording()
            audioThread = Thread(
                { runAudioLoop(recorder, encoder, minBuf) },
                "OpenDigiCam-AudioEncoder"
            ).apply { start() }
        } else {
            recorder.release()
            encoder.stop()
            encoder.release()
            audioEncoder = null
        }
    }

    private fun runAudioLoop(recorder: AudioRecord, encoder: MediaCodec, bufferSize: Int) {
        val pcmBuffer = ByteArray(bufferSize)
        val info = MediaCodec.BufferInfo()
        val startNs = System.nanoTime()

        while (running.get()) {
            val read = recorder.read(pcmBuffer, 0, pcmBuffer.size)
            if (read > 0) {
                val inputIndex = encoder.dequeueInputBuffer(10_000)
                if (inputIndex >= 0) {
                    val inputBuf = encoder.getInputBuffer(inputIndex)
                    inputBuf?.clear()
                    inputBuf?.put(pcmBuffer, 0, read)
                    val ptsUs = (System.nanoTime() - startNs) / 1_000L
                    encoder.queueInputBuffer(inputIndex, 0, read, ptsUs, 0)
                }
            }
            drainAudioEncoder(encoder, info, endOfStream = false)
        }

        val eosIdx = encoder.dequeueInputBuffer(10_000)
        if (eosIdx >= 0) {
            val ptsUs = (System.nanoTime() - startNs) / 1_000L
            encoder.queueInputBuffer(eosIdx, 0, 0, ptsUs, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
        }
        drainAudioEncoder(encoder, info, endOfStream = true)
    }

    private fun drainAudioEncoder(
        encoder: MediaCodec,
        info: MediaCodec.BufferInfo,
        endOfStream: Boolean,
    ) {
        while (true) {
            val outIdx = encoder.dequeueOutputBuffer(info, if (endOfStream) 10_000 else 0)
            when {
                outIdx == MediaCodec.INFO_TRY_AGAIN_LATER -> {
                    if (!endOfStream) return
                }
                outIdx == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED -> {
                    synchronized(muxerLock) {
                        if (audioTrackIndex == -1) {
                            audioTrackIndex = muxer.addTrack(encoder.outputFormat)
                            maybeStartMuxerLocked()
                        }
                    }
                }
                outIdx >= 0 -> {
                    val encodedData = encoder.getOutputBuffer(outIdx)
                    if (encodedData != null && (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG) == 0 && info.size > 0) {
                        synchronized(muxerLock) {
                            if (muxerStarted && audioTrackIndex >= 0) {
                                encodedData.position(info.offset)
                                encodedData.limit(info.offset + info.size)
                                muxer.writeSampleData(audioTrackIndex, encodedData, info)
                            }
                        }
                    }
                    encoder.releaseOutputBuffer(outIdx, false)
                    if ((info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0) {
                        return
                    }
                }
            }
        }
    }

    /**
     * Menggambar satu frame Bitmap hasil pemrosesan Rust ke Surface input MediaCodec dan menguras buffer H.264.
     */
    fun encodeFrame(bitmap: Bitmap) {
        if (!running.get()) return
        val canvas = inputSurface.lockCanvas(null)
        try {
            val dst = Rect(0, 0, canvas.width, canvas.height)
            canvas.drawBitmap(bitmap, null, dst, paint)
        } finally {
            inputSurface.unlockCanvasAndPost(canvas)
        }
        drainVideoEncoder(endOfStream = false)
    }

    private fun drainVideoEncoder(endOfStream: Boolean) {
        if (endOfStream) {
            videoEncoder.signalEndOfInputStream()
        }
        val info = MediaCodec.BufferInfo()
        while (true) {
            val outIdx = videoEncoder.dequeueOutputBuffer(info, if (endOfStream) 10_000 else 0)
            when {
                outIdx == MediaCodec.INFO_TRY_AGAIN_LATER -> {
                    if (!endOfStream) return
                }
                outIdx == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED -> {
                    synchronized(muxerLock) {
                        if (videoTrackIndex == -1) {
                            videoTrackIndex = muxer.addTrack(videoEncoder.outputFormat)
                            maybeStartMuxerLocked()
                        }
                    }
                }
                outIdx >= 0 -> {
                    val encodedData = videoEncoder.getOutputBuffer(outIdx)
                    if (encodedData != null && (info.flags and MediaCodec.BUFFER_FLAG_CODEC_CONFIG) == 0 && info.size > 0) {
                        synchronized(muxerLock) {
                            if (muxerStarted && videoTrackIndex >= 0) {
                                if (firstVideoPtsUs < 0L) {
                                    firstVideoPtsUs = info.presentationTimeUs
                                }
                                val normalizedPts = (info.presentationTimeUs - firstVideoPtsUs)
                                    .coerceAtLeast(lastVideoPtsUs)
                                lastVideoPtsUs = normalizedPts
                                val normalizedInfo = MediaCodec.BufferInfo().apply {
                                    set(info.offset, info.size, normalizedPts, info.flags)
                                }
                                encodedData.position(info.offset)
                                encodedData.limit(info.offset + info.size)
                                muxer.writeSampleData(videoTrackIndex, encodedData, normalizedInfo)
                            }
                        }
                    }
                    videoEncoder.releaseOutputBuffer(outIdx, false)
                    if ((info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM) != 0) {
                        return
                    }
                }
            }
        }
    }

    private fun maybeStartMuxerLocked() {
        if (muxerStarted) return
        val audioReady = !audioEnabled || audioEncoder == null || audioTrackIndex >= 0
        if (videoTrackIndex >= 0 && audioReady) {
            muxer.start()
            muxerStarted = true
        }
    }

    fun finish(): File {
        if (running.compareAndSet(true, false)) {
            runCatching { drainVideoEncoder(endOfStream = true) }
            runCatching { audioThread?.join(2000) }
            runCatching {
                audioRecord?.stop()
                audioRecord?.release()
            }
            runCatching {
                audioEncoder?.stop()
                audioEncoder?.release()
            }
            runCatching {
                videoEncoder.stop()
                videoEncoder.release()
                inputSurface.release()
            }
            synchronized(muxerLock) {
                if (muxerStarted) {
                    runCatching { muxer.stop() }
                }
                runCatching { muxer.release() }
            }
        }
        return outputFile
    }
}
