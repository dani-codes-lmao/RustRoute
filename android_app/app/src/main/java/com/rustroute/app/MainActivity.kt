package com.rustroute.app

import android.Manifest
import android.annotation.SuppressLint
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Bundle
import android.os.Looper
import android.speech.tts.TextToSpeech
import android.widget.Button
import android.widget.TextView
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import com.google.android.gms.location.*
import org.maplibre.android.MapLibre
import org.maplibre.android.camera.CameraPosition
import org.maplibre.android.camera.CameraUpdateFactory
import org.maplibre.android.geometry.LatLng
import org.maplibre.android.location.LocationComponentActivationOptions
import org.maplibre.android.location.modes.CameraMode
import org.maplibre.android.location.modes.RenderMode
import org.maplibre.android.maps.MapLibreMap
import org.maplibre.android.maps.MapView
import org.maplibre.android.maps.Style
import org.maplibre.android.style.layers.LineLayer
import org.maplibre.android.style.layers.PropertyFactory.*
import org.maplibre.android.style.sources.GeoJsonSource
import uniffi.nav_core.EngineFrame
import uniffi.nav_core.NavigationEngine
import uniffi.nav_core.createEngine
import java.util.Locale
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {
    private lateinit var mapView: MapView
    private var map: MapLibreMap? = null
    private lateinit var tts: TextToSpeech
    private lateinit var banner: TextView
    private lateinit var recenterBtn: Button
    private lateinit var fusedLocationClient: FusedLocationProviderClient

    // The entire app brain lives inside this single Rust object
    private lateinit var rustEngine: NavigationEngine

    private var lastLat = 46.8815
    private var lastLon = 17.4411
    private var lastBearing = 0.0
    private var followCamera = true
    private var lastSpoken = ""

    private val permissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted) bindGpsHardware()
        else banner.text = "Location permission denied."
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        MapLibre.getInstance(this)
        setContentView(R.layout.activity_main)

        banner = findViewById(R.id.instructionBanner)
        recenterBtn = findViewById(R.id.recenterButton)
        fusedLocationClient = LocationServices.getFusedLocationProviderClient(this)

        try {
            rustEngine = createEngine()
        } catch (e: Throwable) {
            banner.text = "Rust Init Error: ${e.message}"
            return
        }

        tts = TextToSpeech(this) { status ->
            if (status == TextToSpeech.SUCCESS) {
                tts.language = Locale.US
                tts.setPitch(0.8f)
                tts.setSpeechRate(1.15f)
            }
        }

        recenterBtn.setOnClickListener {
            followCamera = true
            moveCamera(tilt = 50.0, zoom = 17.0)
        }

        mapView = findViewById(R.id.mapView)
        mapView.onCreate(savedInstanceState)
        mapView.getMapAsync { mapLibreMap ->
            map = mapLibreMap

            mapLibreMap.uiSettings.isZoomGesturesEnabled = true
            mapLibreMap.uiSettings.isScrollGesturesEnabled = true
            mapLibreMap.uiSettings.isTiltGesturesEnabled = true
            mapLibreMap.uiSettings.isRotateGesturesEnabled = true

            mapLibreMap.addOnCameraMoveStartedListener { reason ->
                if (reason == MapLibreMap.OnCameraMoveStartedListener.REASON_API_GESTURE) {
                    followCamera = false
                }
            }

            val styleUrl = "https://" + "tiles.openfreemap.org" + "/styles/liberty"
            mapLibreMap.setStyle(styleUrl) { style ->
                style.addSource(GeoJsonSource("route-source"))
                style.addLayer(
                    LineLayer("route-layer", "route-source").withProperties(
                        lineColor(Color.parseColor("#FF5722")),
                        lineWidth(7f)
                    )
                )

                mapLibreMap.cameraPosition = CameraPosition.Builder()
                    .target(LatLng(lastLat, lastLon))
                    .zoom(14.0)
                    .build()

                if (ContextCompat.checkSelfPermission(this, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED) {
                    bindGpsHardware()
                } else {
                    permissionLauncher.launch(Manifest.permission.ACCESS_FINE_LOCATION)
                }
            }

            // Pass tap coordinates straight to Rust
            mapLibreMap.addOnMapClickListener { dest ->
                banner.text = "Calculating route..."
                speak("Calculating route.")
                thread {
                    val frame = rustEngine.setDestination(dest.latitude, dest.longitude)
                    runOnUiThread {
                        renderFrame(frame)
                        if (frame.isNavigating) {
                            followCamera = true
                            moveCamera(tilt = 50.0, zoom = 17.0)
                        }
                    }
                }
                true
            }
        }
    }

    // Pure UI renderer: paints whatever Rust tells it to paint
    private fun renderFrame(frame: EngineFrame) {
        banner.text = frame.bannerText
        frame.voiceText?.let { speak(it) }
        frame.routeGeojson?.let { json ->
            map?.style?.getSourceAs<GeoJsonSource>("route-source")?.setGeoJson(json)
        }
    }

    private fun moveCamera(tilt: Double, zoom: Double) {
        val pos = CameraPosition.Builder()
            .target(LatLng(lastLat, lastLon))
            .zoom(zoom)
            .tilt(tilt)
            .bearing(lastBearing)
            .build()
        map?.animateCamera(CameraUpdateFactory.newCameraPosition(pos), 500)
    }

    private fun speak(text: String) {
        if (text != lastSpoken) {
            lastSpoken = text
            tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "rustroute_tts")
        }
    }

    @SuppressLint("MissingPermission")
    private fun bindGpsHardware() {
        val mapLibreMap = map ?: return
        val style: Style = mapLibreMap.style ?: return

        mapLibreMap.locationComponent.apply {
            activateLocationComponent(LocationComponentActivationOptions.builder(this@MainActivity, style).build())
            isLocationComponentEnabled = true
            cameraMode = CameraMode.NONE
            renderMode = RenderMode.COMPASS
        }

        fusedLocationClient.lastLocation.addOnSuccessListener { loc ->
            if (loc != null) {
                lastLat = loc.latitude
                lastLon = loc.longitude
                moveCamera(tilt = 45.0, zoom = 16.0)
                thread { rustEngine.onGpsTick(lastLat, lastLon) }
            }
        }

        val req = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, 1000L).build()
        fusedLocationClient.requestLocationUpdates(req, object : LocationCallback() {
            override fun onLocationResult(res: LocationResult) {
                val loc = res.lastLocation ?: return
                lastLat = loc.latitude
                lastLon = loc.longitude
                if (loc.hasBearing()) lastBearing = loc.bearing.toDouble()

                if (followCamera) moveCamera(tilt = 50.0, zoom = 17.0)

                // Feed raw GPS tick straight into Rust on a background thread
                thread {
                    val frame = rustEngine.onGpsTick(lastLat, lastLon)
                    runOnUiThread { renderFrame(frame) }
                }
            }
        }, Looper.getMainLooper())
    }

    override fun onStart() { super.onStart(); mapView.onStart() }
    override fun onResume() { super.onResume(); mapView.onResume() }
    override fun onPause() { super.onPause(); mapView.onPause() }
    override fun onStop() { super.onStop(); mapView.onStop() }
    override fun onDestroy() { super.onDestroy(); mapView.onDestroy(); tts.shutdown() }
}
