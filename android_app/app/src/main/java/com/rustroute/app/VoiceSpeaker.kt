package com.rustroute.app

import android.content.Context
import android.speech.tts.TextToSpeech
import java.util.Locale

class VoiceSpeaker(context: Context) {
    private var lastSpoken = ""
    private val tts = TextToSpeech(context) { status ->
        if (status == TextToSpeech.SUCCESS) {
            tts.language = Locale.US
            tts.setPitch(0.8f)
            tts.setSpeechRate(1.15f)
        }
    }

    fun speak(text: String) {
        if (text != lastSpoken) {
            lastSpoken = text
            tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "rustroute_tts")
        }
    }

    fun shutdown() {
        tts.shutdown()
    }
}
