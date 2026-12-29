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
import android.widget.Toast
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
import org.maplibre.geojson.Feature
import org.maplibre.geojson.LineString
import org.maplibre.geojson.Point
import uniffi.nav_core.NavigationSession
import uniffi.nav_core.startNavigation
import java.util.Locale
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {
    private lateinit var mapView: MapView
    private var map: MapLibreMap? = null
    private lateinit var tts: TextToSpeech
    private lateinit var banner: TextView
    private lateinit var recenterBtn: Button
    private lateinit var fusedLocationClient: FusedLocationProviderClient

    private var currentLat = 46.8815
    private var currentLon = 17.4411
    private var currentBearing = 0.0
    private var followUser = true

    private var navSession: NavigationSession? = null
    private var destinationLatLng: LatLng? = null
    private var isCalculating = false
    private var lastSpokenText = ""

    private val locationPermissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted) enableLocationAndTracking()
        else banner.text = "Location permission denied."
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        MapLibre.getInstance(this)
        setContentView(R.layout.activity_main)

        banner = findViewById(R.id.instructionBanner)
        recenterBtn = findViewById(R.id.recenterButton)
        fusedLocationClient = LocationServices.getFusedLocationProviderClient(this)

        tts = TextToSpeech(this) { status ->
            if (status == TextToSpeech.SUCCESS) {
                tts.language = Locale.US
                tts.setPitch(0.8f)
                tts.setSpeechRate(1.15f)
            }
        }

        recenterBtn.setOnClickListener {
            followUser = true
            snapToDrivingCamera(tilt = 50.0, zoom = 17.0)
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
                    followUser = false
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
                    .target(LatLng(currentLat, currentLon))
                    .zoom(14.0)
                    .build()

                checkAndRequestLocation()
            }

            mapLibreMap.addOnMapClickListener { dest ->
                destinationLatLng = dest
                requestRouteTo(dest, isReroute = false)
                true
            }
        }
    }

    private fun requestRouteTo(dest: LatLng, isReroute: Boolean) {
        if (isCalculating) return
        isCalculating = true

        if (!isReroute) {
            speakRobotic("Calculating route.")
            banner.text = "Calculating route..."
        }

        thread {
            try {
                val session = startNavigation(currentLat, currentLon, dest.latitude, dest.longitude)
                runOnUiThread {
                    isCalculating = false
                    if (session != null) {
                        navSession = session
                        val points = session.getGeometry().map { Point.fromLngLat(it.lon, it.lat) }
                        map?.style?.getSourceAs<GeoJsonSource>("route-source")
                            ?.setGeoJson(Feature.fromGeometry(LineString.fromLngLats(points)))

                        followUser = true
                        snapToDrivingCamera(tilt = 50.0, zoom = 17.0)
                        banner.text = "Route active • Follow orange line"
                        if (!isReroute) speakRobotic("Route ready. Follow the orange line.")
                    } else {
                        banner.text = "Could not find a route."
                    }
                }
            } catch (e: Throwable) {
                runOnUiThread {
                    isCalculating = false
                    banner.text = "Rust Error: ${e.message}"
                    Toast.makeText(this, "Error: ${e.message}", Toast.LENGTH_LONG).show()
                }
            }
        }
    }

    private fun snapToDrivingCamera(tilt: Double, zoom: Double) {
        val pos = CameraPosition.Builder()
            .target(LatLng(currentLat, currentLon))
            .zoom(zoom)
            .tilt(tilt)
            .bearing(currentBearing)
            .build()
        map?.animateCamera(CameraUpdateFactory.newCameraPosition(pos), 500)
    }

    private fun speakRobotic(text: String) {
        if (text != lastSpokenText) {
            lastSpokenText = text
            tts.speak(text, TextToSpeech.QUEUE_FLUSH, null, "rustroute_tts")
        }
    }

    private fun checkAndRequestLocation() {
        if (ContextCompat.checkSelfPermission(this, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED) {
            enableLocationAndTracking()
        } else {
            locationPermissionLauncher.launch(Manifest.permission.ACCESS_FINE_LOCATION)
        }
    }

    @SuppressLint("MissingPermission")
    private fun enableLocationAndTracking() {
        val mapLibreMap = map ?: return
        val style: Style = mapLibreMap.style ?: return

        val locationComponent = mapLibreMap.locationComponent
        locationComponent.activateLocationComponent(
            LocationComponentActivationOptions.builder(this, style).build()
        )
        locationComponent.isLocationComponentEnabled = true
        locationComponent.cameraMode = CameraMode.NONE
        locationComponent.renderMode = RenderMode.COMPASS

        fusedLocationClient.lastLocation.addOnSuccessListener { loc ->
            if (loc != null) {
                currentLat = loc.latitude
                currentLon = loc.longitude
                snapToDrivingCamera(tilt = 45.0, zoom = 16.0)
            }
        }

        val req = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, 1000L).build()
        fusedLocationClient.requestLocationUpdates(req, object : LocationCallback() {
            override fun onLocationResult(res: LocationResult) {
                val loc = res.lastLocation ?: return
                currentLat = loc.latitude
                currentLon = loc.longitude
                if (loc.hasBearing()) currentBearing = loc.bearing.toDouble()

                if (followUser) {
                    snapToDrivingCamera(tilt = 50.0, zoom = 17.0)
                }

                val session = navSession ?: return
                val update = session.updateGps(currentLat, currentLon)
                banner.text = update.bannerText

                update.voiceInstruction?.let { speakRobotic(it) }

                if (update.isOffRoute) {
                    destinationLatLng?.let { requestRouteTo(it, isReroute = true) }
                } else if (update.arrived) {
                    navSession = null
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
