package com.rustroute.app

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Color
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

class MapController(
    private val context: Context,
    private val mapView: MapView,
    private val onMapTapped: (LatLng) -> Unit
) {
    private var map: MapLibreMap? = null
    var followCamera = true

    fun init(onStyleReady: () -> Unit) {
        mapView.getMapAsync { mapLibreMap ->
            map = mapLibreMap

            mapLibreMap.uiSettings.apply {
                isZoomGesturesEnabled = true
                isScrollGesturesEnabled = true
                isTiltGesturesEnabled = true
                isRotateGesturesEnabled = true
            }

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
                    .target(LatLng(46.8815, 17.4411))
                    .zoom(14.0)
                    .build()

                onStyleReady()
            }

            mapLibreMap.addOnMapClickListener { dest ->
                onMapTapped(dest)
                true
            }
        }
    }

    @SuppressLint("MissingPermission")
    fun enableBlueDot() {
        val mapLibreMap = map ?: return
        val style = mapLibreMap.style ?: return
        mapLibreMap.locationComponent.apply {
            activateLocationComponent(LocationComponentActivationOptions.builder(context, style).build())
            isLocationComponentEnabled = true
            cameraMode = CameraMode.NONE
            renderMode = RenderMode.COMPASS
        }
    }

    fun updateRouteGeoJson(json: String) {
        map?.style?.getSourceAs<GeoJsonSource>("route-source")?.setGeoJson(json)
    }

    fun moveCamera(lat: Double, lon: Double, bearing: Double, tilt: Double, zoom: Double) {
        val pos = CameraPosition.Builder()
            .target(LatLng(lat, lon))
            .zoom(zoom)
            .tilt(tilt)
            .bearing(bearing)
            .build()
        map?.animateCamera(CameraUpdateFactory.newCameraPosition(pos), 500)
    }
}
