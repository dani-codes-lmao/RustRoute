package com.rustroute.app

import android.Manifest
import android.annotation.SuppressLint
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Bundle
import android.os.Looper
import android.speech.tts.TextToSpeech
import android.widget.TextView
import android.widget.Toast
import androidx.activity.result.contract.ActivityResultContracts
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import com.google.android.gms.location.*
import org.maplibre.android.MapLibre
import org.maplibre.android.camera.CameraPosition
import org.maplibre.android.camera.CameraUpdateFactory
import org.maplibre.android.geometry.LatLng
import org.maplibre.android.maps.MapLibreMap
import org.maplibre.android.maps.MapView
import org.maplibre.android.style.layers.LineLayer
import org.maplibre.android.style.layers.PropertyFactory.*
import org.maplibre.android.style.sources.GeoJsonSource
import org.maplibre.geojson.Feature
import org.maplibre.geojson.LineString
import org.maplibre.geojson.Point
import uniffi.nav_core.RouteResult
import uniffi.nav_core.calculateRoute
import uniffi.nav_core.checkGpsProgress
import java.util.Locale
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {
    private lateinit var mapView: MapView
    private var map: MapLibreMap? = null
    private lateinit var tts: TextToSpeech
    private lateinit var banner: TextView
    private lateinit var fusedLocationClient: FusedLocationProviderClient

    private var currentLat = 46.8815 // Default: Tapolca
    private var currentLon = 17.4411
    private var activeRoute: RouteResult? = null
    private var lastSpokenText = ""

    // MUST be registered at class level before onStart/onResume!
    private val locationPermissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted) {
            startGpsTracking()
        } else {
            banner.text = "Location permission denied. Using default location."
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        MapLibre.getInstance(this)
        setContentView(R.layout.activity_main)

        banner = findViewById(R.id.instructionBanner)
        fusedLocationClient = LocationServices.getFusedLocationProviderClient(this)

        // 1. Robotic Voice Setup
        tts = TextToSpeech(this) { status ->
            if (status == TextToSpeech.SUCCESS) {
                tts.language = Locale.US
                tts.setPitch(0.8f)
                tts.setSpeechRate(1.15f)
            }
        }

        // 2. MapLibre Setup
        mapView = findViewById(R.id.mapView)
        mapView.onCreate(savedInstanceState)
        mapView.getMapAsync { mapLibreMap ->
            map = mapLibreMap
            mapLibreMap.setStyle("https://tiles.openfreemap.org/styles/liberty") { style ->
                style.addSource(GeoJsonSource("route-source"))
                style.addLayer(
                    LineLayer("route-layer", "route-source").withProperties(
                        lineColor(Color.parseColor("#FF5722")),
                        lineWidth(6f)
                    )
                )

                mapLibreMap.cameraPosition = CameraPosition.Builder()
                    .target(LatLng(currentLat, currentLon))
                    .zoom(15.0)
                    .build()

                checkAndRequestLocation()
            }

            // Tap anywhere on map to route
            mapLibreMap.addOnMapClickListener { dest ->
                speakRobotic("Calculating route.")
                banner.text = "Calculating route..."

                thread {
                    try {
                        val route = calculateRoute(currentLat, currentLon, dest.latitude, dest.longitude)
                        runOnUiThread {
                            if (route != null) {
                                activeRoute = route
                                drawRouteLine(route)
                                banner.text = "Route ready! Start moving."
                                speakRobotic("Route ready. Follow the orange line.")
                            } else {
                                banner.text = "Could not find a route."
                            }
                        }
                    } catch (e: Throwable) {
                        runOnUiThread {
                            banner.text = "Rust Error: ${e.message}"
                            Toast.makeText(this, "Error: ${e.message}", Toast.LENGTH_LONG).show()
                        }
                    }
                }
                true
            }
        }
    }

    private fun drawRouteLine(route: RouteResult) {
        val points = route.geometry.map { Point.fromLngLat(it.lon, it.lat) }
        val lineString = LineString.fromLngLats(points)
        map?.style?.getSourceAs<GeoJsonSource>("route-source")?.setGeoJson(Feature.fromGeometry(lineString))
    }

    private fun speakRobotic(text: String) {
        if (text != lastSpokenText) {
            lastSpokenText = text
            tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "rustroute_tts")
        }
    }

    private fun checkAndRequestLocation() {
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED) {
            startGpsTracking()
        } else {
            locationPermissionLauncher.launch(Manifest.permission.ACCESS_FINE_LOCATION)
        }
    }

    @SuppressLint("MissingPermission")
    private fun startGpsTracking() {
        val req = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, 1000L).build()
        fusedLocationClient.requestLocationUpdates(req, object : LocationCallback() {
            override fun onLocationResult(res: LocationResult) {
                val loc = res.lastLocation ?: return
                currentLat = loc.latitude
                currentLon = loc.longitude

                map?.animateCamera(CameraUpdateFactory.newLatLng(LatLng(currentLat, currentLon)))

                val route = activeRoute ?: return
                try {
                    val instruction = checkGpsProgress(currentLat, currentLon, route)
                    if (instruction != null) {
                        banner.text = instruction
                        speakRobotic(instruction)
                    }
                } catch (_: Throwable) {}
            }
        }, Looper.getMainLooper())
    }

    override fun onStart() { super.onStart(); mapView.onStart() }
    override fun onResume() { super.onResume(); mapView.onResume() }
    override fun onPause() { super.onPause(); mapView.onPause() }
    override fun onStop() { super.onStop(); mapView.onStop() }
    override fun onDestroy() { super.onDestroy(); mapView.onDestroy(); tts.shutdown() }
}
