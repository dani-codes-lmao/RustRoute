package com.rustroute.app

import android.content.Context
import android.os.Handler
import android.os.Looper
import android.speech.tts.TextToSpeech
import android.speech.tts.UtteranceProgressListener
import java.util.ArrayDeque
import java.util.Locale

class VoiceController(context: Context) {
    private val mainHandler = Handler(Looper.getMainLooper())
    private val speechQueue = ArrayDeque<Pair<Boolean, String>>()
    private var currentLocalTag: String = ""

    private lateinit var enTts: TextToSpeech
    private lateinit var localTts: TextToSpeech

    init {
        val progressListener = object : UtteranceProgressListener() {
            override fun onStart(utteranceId: String?) {}
            override fun onError(utteranceId: String?) {
                mainHandler.post { playNextChunk() }
            }
            override fun onDone(utteranceId: String?) {
                mainHandler.post { playNextChunk() }
            }
        }

        enTts = TextToSpeech(context) { status ->
            if (status == TextToSpeech.SUCCESS) {
                enTts.language = Locale.US
                enTts.setPitch(0.8f)
                enTts.setSpeechRate(1.15f)
                enTts.setOnUtteranceProgressListener(progressListener)
            }
        }

        localTts = TextToSpeech(context) { status ->
            if (status == TextToSpeech.SUCCESS) {
                preloadLanguage("hu-HU")
                localTts.setPitch(0.8f)
                localTts.setSpeechRate(1.15f)
                localTts.setOnUtteranceProgressListener(progressListener)
            }
        }
    }

    fun preloadLanguage(langCode: String) {
        if (langCode == "auto" || langCode.startsWith("en") || currentLocalTag == langCode) return
        val loc = Locale.forLanguageTag(langCode)
        if (localTts.isLanguageAvailable(loc) >= TextToSpeech.LANG_AVAILABLE) {
            localTts.language = loc
            currentLocalTag = langCode
        }
    }

    fun speak(text: String) {
        mainHandler.post {
            enTts.stop()
            localTts.stop()
            speechQueue.clear()

            val segments = text.split("||")
            var i = 0
            while (i < segments.size) {
                val enPart = segments[i].trim()
                if (enPart.isNotEmpty()) {
                    speechQueue.addLast(Pair(false, enPart))
                }
                if (i + 2 < segments.size) {
                    val langTag = segments[i + 1]
                    val localStreet = segments[i + 2].trim()
                    preloadLanguage(langTag)
                    if (localStreet.isNotEmpty()) {
                        speechQueue.addLast(Pair(true, localStreet))
                    }
                }
                i += 3
            }

            playNextChunk()
        }
    }

    private fun playNextChunk() {
        val next = speechQueue.pollFirst() ?: return
        val (isLocal, phrase) = next
        if (isLocal && currentLocalTag.isNotEmpty()) {
            localTts.speak(phrase, TextToSpeech.QUEUE_FLUSH, null, "rr_local")
        } else {
            enTts.speak(phrase, TextToSpeech.QUEUE_FLUSH, null, "rr_en")
        }
    }

    fun shutdown() {
        enTts.shutdown()
        localTts.shutdown()
    }
}
