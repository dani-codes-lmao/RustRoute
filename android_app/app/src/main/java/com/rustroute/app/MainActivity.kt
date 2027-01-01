package com.rustroute.app

import android.Manifest
import android.annotation.SuppressLint
import android.content.pm.PackageManager
import android.graphics.Color
import android.os.Bundle
import android.os.Looper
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
import org.maplibre.android.style.layers.LineLayer
import org.maplibre.android.style.layers.PropertyFactory.*
import org.maplibre.android.style.sources.GeoJsonSource
import uniffi.nav_core.NavigationEngine
import uniffi.nav_core.PlatformBridge
import uniffi.nav_core.createEngine
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity(), PlatformBridge {
    private lateinit var mapView: MapView
    private var map: MapLibreMap? = null
    private lateinit var voiceController: VoiceController
    private lateinit var banner: TextView
    private lateinit var rust: NavigationEngine

    private val permissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted) bindGps()
        else banner.text = "Location permission denied."
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        MapLibre.getInstance(this)
        setContentView(R.layout.activity_main)

        banner = findViewById(R.id.instructionBanner)
        mapView = findViewById(R.id.mapView)
        mapView.onCreate(savedInstanceState)

        voiceController = VoiceController(this)
        rust = createEngine(this)
        SettingsController(this, rust, voiceController)

        findViewById<Button>(R.id.recenterButton).setOnClickListener {
            rust.onRecenterClicked()
        }

        findViewById<Button>(R.id.cancelRouteButton).setOnClickListener {
            rust.onCancelRoute()
        }

        mapView.getMapAsync { m ->
            map = m
            m.addOnCameraMoveStartedListener { reason ->
                if (reason == MapLibreMap.OnCameraMoveStartedListener.REASON_API_GESTURE) {
                    rust.onCameraDragged()
                }
            }

            val styleUrl = "https://" + "tiles.openfreemap.org" + "/styles/liberty"
            m.setStyle(styleUrl) { style ->
                style.addSource(GeoJsonSource("route-source"))
                style.addLayer(
                    LineLayer("route-layer", "route-source").withProperties(
                        lineColor(Color.parseColor("#FF5722")),
                        lineWidth(7f)
                    )
                )
                rust.onMapReady()

                if (ContextCompat.checkSelfPermission(this, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED) {
                    bindGps()
                } else {
                    permissionLauncher.launch(Manifest.permission.ACCESS_FINE_LOCATION)
                }
            }

            m.addOnMapClickListener { dest ->
                thread { rust.onMapTapped(dest.latitude, dest.longitude) }
                true
            }
        }
    }

    override fun speak(text: String) {
        voiceController.speak(text)
    }

    override fun setBanner(text: String) {
        runOnUiThread { banner.text = text }
    }

    override fun drawRoute(geojson: String) {
        runOnUiThread { map?.style?.getSourceAs<GeoJsonSource>("route-source")?.setGeoJson(geojson) }
    }

    override fun moveCamera(lat: Double, lon: Double, bearing: Double, tilt: Double, zoom: Double) {
        runOnUiThread {
            val pos = CameraPosition.Builder()
                .target(LatLng(lat, lon))
                .zoom(zoom)
                .tilt(tilt)
                .bearing(bearing)
                .build()
            map?.animateCamera(CameraUpdateFactory.newCameraPosition(pos), 500)
        }
    }

    @SuppressLint("MissingPermission")
    private fun bindGps() {
        val m = map ?: return
        val style = m.style ?: return
        m.locationComponent.apply {
            activateLocationComponent(LocationComponentActivationOptions.builder(this@MainActivity, style).build())
            isLocationComponentEnabled = true
            cameraMode = CameraMode.NONE
            renderMode = RenderMode.COMPASS
        }

        val client = LocationServices.getFusedLocationProviderClient(this)
        val req = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, 1000L).build()
        client.requestLocationUpdates(req, object : LocationCallback() {
            override fun onLocationResult(res: LocationResult) {
                val loc = res.lastLocation ?: return
                thread {
                    rust.onGpsHardwareTick(loc.latitude, loc.longitude, loc.bearing.toDouble(), loc.hasBearing())
                }
            }
        }, Looper.getMainLooper())
    }

    override fun onStart() { super.onStart(); mapView.onStart() }
    override fun onResume() { super.onResume(); mapView.onResume() }
    override fun onPause() { super.onPause(); mapView.onPause() }
    override fun onStop() { super.onStop(); mapView.onStop() }
    override fun onDestroy() {
        super.onDestroy()
        mapView.onDestroy()
        voiceController.shutdown()
    }
}
