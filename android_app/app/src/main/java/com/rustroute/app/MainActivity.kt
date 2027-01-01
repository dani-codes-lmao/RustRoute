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
import org.maplibre.android.style.layers.LineLayer
import org.maplibre.android.style.layers.PropertyFactory.*
import org.maplibre.android.style.sources.GeoJsonSource
import uniffi.nav_core.NavigationEngine
import uniffi.nav_core.PlatformBridge
import uniffi.nav_core.createEngine
import java.util.Locale
import kotlin.concurrent.thread
import android.view.View
import android.view.ViewGroup
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.LinearLayout
import android.widget.Spinner

class MainActivity : AppCompatActivity(), PlatformBridge {
    private lateinit var mapView: MapView
    private var map: MapLibreMap? = null
    private lateinit var tts: TextToSpeech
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

        tts = TextToSpeech(this) { status ->
            if (status == TextToSpeech.SUCCESS) {
                tts.language = Locale.US
                tts.setPitch(0.8f)
                tts.setSpeechRate(1.15f)
            }
        }

        rust = createEngine(this)

        val settingsPanel = findViewById<LinearLayout>(R.id.settingsPanel)
        val settingsButton = findViewById<Button>(R.id.settingsButton)
        val languageSpinner = findViewById<Spinner>(R.id.languageSpinner)

        settingsButton.setOnClickListener {
            val isOpen = rust.onSettingsClicked()
            settingsPanel.visibility = if (isOpen) View.VISIBLE else View.GONE
        }

        val languages = rust.getAvailableLanguages()
        val labels = languages.map { it.label }

        val adapter = object : ArrayAdapter<String>(
            this,
            android.R.layout.simple_spinner_item,
            labels
        ) {
            override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
                val view = super.getView(position, convertView, parent) as TextView
                view.setTextColor(Color.WHITE)
                view.textSize = 16f
                return view
            }

            override fun getDropDownView(position: Int, convertView: View?, parent: ViewGroup): View {
                val view = super.getDropDownView(position, convertView, parent) as TextView
                view.setTextColor(Color.WHITE)
                view.setBackgroundColor(Color.parseColor("#222222"))
                view.setPadding(32, 24, 32, 24)
                view.textSize = 16f
                return view
            }
        }
        adapter.setDropDownViewResource(android.R.layout.simple_spinner_dropdown_item)
        languageSpinner.adapter = adapter

        val currentCode = rust.getSelectedLanguage()
        val initialIndex = languages.indexOfFirst { it.code == currentCode }.coerceAtLeast(0)
        languageSpinner.setSelection(initialIndex, false)

        languageSpinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                val chosen = languages[position]
                rust.onLanguageSelected(chosen.code)
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }

        findViewById<Button>(R.id.recenterButton).setOnClickListener {
            rust.onRecenterClicked()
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
        runOnUiThread {
            val segments = text.split("||")
            var isFirst = true
            var i = 0
            while (i < segments.size) {
                val part = segments[i]
                if (part.isNotEmpty()) {
                    val mode = if (isFirst) TextToSpeech.QUEUE_FLUSH else TextToSpeech.QUEUE_ADD
                    isFirst = false
                    tts.language = Locale.US
                    tts.speak(part, mode, null, "rr_en_$i")
                }
                if (i + 2 < segments.size) {
                    val langTag = segments[i + 1]
                    val localStreet = segments[i + 2]
                    val mode = if (isFirst) TextToSpeech.QUEUE_FLUSH else TextToSpeech.QUEUE_ADD
                    isFirst = false

                    val targetLocale = Locale.forLanguageTag(langTag)
                    if (tts.isLanguageAvailable(targetLocale) >= TextToSpeech.LANG_AVAILABLE) {
                        tts.language = targetLocale
                    } else {
                        tts.language = Locale.US
                    }
                    tts.speak(localStreet, mode, null, "rr_local_$i")
                    tts.language = Locale.US
                }
                i += 3
            }
        }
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
    override fun onDestroy() { super.onDestroy(); mapView.onDestroy(); tts.shutdown() }
}
