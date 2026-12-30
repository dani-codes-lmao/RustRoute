package com.rustroute.app

import android.os.Bundle
import android.widget.Button
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import org.maplibre.android.MapLibre
import org.maplibre.android.maps.MapView
import uniffi.nav_core.EngineFrame
import uniffi.nav_core.NavigationEngine
import uniffi.nav_core.createEngine
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {
    private lateinit var mapView: MapView
    private lateinit var banner: TextView
    private lateinit var speaker: VoiceSpeaker
    private lateinit var mapController: MapController
    private lateinit var gpsTracker: GpsTracker
    private lateinit var rustEngine: NavigationEngine

    private var lastLat = 46.8815
    private var lastLon = 17.4411
    private var lastBearing = 0.0

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        MapLibre.getInstance(this)
        setContentView(R.layout.activity_main)

        banner = findViewById(R.id.instructionBanner)
        mapView = findViewById(R.id.mapView)
        mapView.onCreate(savedInstanceState)

        speaker = VoiceSpeaker(this)

        try {
            rustEngine = createEngine()
        } catch (e: Throwable) {
            banner.text = "Rust Init Error: ${e.message}"
            return
        }

        gpsTracker = GpsTracker(
            activity = this,
            onLocationUpdate = { lat, lon, bearing ->
                lastLat = lat
                lastLon = lon
                if (bearing != null) lastBearing = bearing

                if (mapController.followCamera) {
                    mapController.moveCamera(lastLat, lastLon, lastBearing, tilt = 50.0, zoom = 17.0)
                }

                thread {
                    val frame = rustEngine.onGpsTick(lastLat, lastLon)
                    runOnUiThread { renderFrame(frame) }
                }
            },
            onPermissionDenied = {
                banner.text = "Location permission denied."
            }
        )

        mapController = MapController(this, mapView) { dest ->
            banner.text = "Calculating route..."
            speaker.speak("Calculating route.")
            thread {
                val frame = rustEngine.setDestination(dest.latitude, dest.longitude)
                runOnUiThread {
                    renderFrame(frame)
                    if (frame.isNavigating) {
                        mapController.followCamera = true
                        mapController.moveCamera(lastLat, lastLon, lastBearing, tilt = 50.0, zoom = 17.0)
                    }
                }
            }
        }

        findViewById<Button>(R.id.recenterButton).setOnClickListener {
            mapController.followCamera = true
            mapController.moveCamera(lastLat, lastLon, lastBearing, tilt = 50.0, zoom = 17.0)
        }

        mapController.init {
            mapController.enableBlueDot()
            gpsTracker.start()
        }
    }

    private fun renderFrame(frame: EngineFrame) {
        banner.text = frame.bannerText
        frame.voiceText?.let { speaker.speak(it) }
        frame.routeGeojson?.let { mapController.updateRouteGeoJson(it) }
    }

    override fun onStart() { super.onStart(); mapView.onStart() }
    override fun onResume() { super.onResume(); mapView.onResume() }
    override fun onPause() { super.onPause(); mapView.onPause() }
    override fun onStop() { super.onStop(); mapView.onStop() }
    override fun onDestroy() { super.onDestroy(); mapView.onDestroy(); speaker.shutdown() }
}
