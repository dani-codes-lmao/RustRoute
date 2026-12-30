package com.rustroute.app

import android.Manifest
import android.annotation.SuppressLint
import android.content.pm.PackageManager
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import com.google.android.gms.location.*

class GpsTracker(
    private val activity: ComponentActivity,
    private val onLocationUpdate: (lat: Double, lon: Double, bearing: Double?) -> Unit,
    private val onPermissionDenied: () -> Unit
) {
    private val client = LocationServices.getFusedLocationProviderClient(activity)

    private val permissionLauncher = activity.registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted) startUpdates()
        else onPermissionDenied()
    }

    fun start() {
        val granted = ContextCompat.checkSelfPermission(
            activity,
            Manifest.permission.ACCESS_FINE_LOCATION
        ) == PackageManager.PERMISSION_GRANTED

        if (granted) startUpdates()
        else permissionLauncher.launch(Manifest.permission.ACCESS_FINE_LOCATION)
    }

    @SuppressLint("MissingPermission")
    private fun startUpdates() {
        client.lastLocation.addOnSuccessListener { loc ->
            if (loc != null) {
                val bearing = if (loc.hasBearing()) loc.bearing.toDouble() else null
                onLocationUpdate(loc.latitude, loc.longitude, bearing)
            }
        }

        val req = LocationRequest.Builder(Priority.PRIORITY_HIGH_ACCURACY, 1000L).build()
        client.requestLocationUpdates(req, object : LocationCallback() {
            override fun onLocationResult(res: LocationResult) {
                val loc = res.lastLocation ?: return
                val bearing = if (loc.hasBearing()) loc.bearing.toDouble() else null
                onLocationUpdate(loc.latitude, loc.longitude, bearing)
            }
        }, Looper.getMainLooper())
    }
}
