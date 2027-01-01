package com.rustroute.app

import android.app.Activity
import android.content.Context
import android.graphics.Color
import android.view.View
import android.view.ViewGroup
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.CheckBox
import android.widget.LinearLayout
import android.widget.Spinner
import android.widget.TextView
import uniffi.nav_core.NavigationEngine
import kotlin.concurrent.thread

class SettingsController(
    private val activity: Activity,
    private val rust: NavigationEngine,
    private val voiceController: VoiceController
) {
    private val prefs = activity.getSharedPreferences("rustroute_prefs", Context.MODE_PRIVATE)

    init {
        val settingsPanel = activity.findViewById<LinearLayout>(R.id.settingsPanel)
        val settingsButton = activity.findViewById<Button>(R.id.settingsButton)
        val languageSpinner = activity.findViewById<Spinner>(R.id.languageSpinner)
        val travelModeSpinner = activity.findViewById<Spinner>(R.id.travelModeSpinner)
        val avoidTollsCheckbox = activity.findViewById<CheckBox>(R.id.avoidTollsCheckbox)

        settingsButton.setOnClickListener {
            val isOpen = rust.onSettingsClicked()
            settingsPanel.visibility = if (isOpen) View.VISIBLE else View.GONE
        }

        // 1. Language Dropdown + Persistence
        val languages = rust.getAvailableLanguages()
        val langLabels = languages.map { it.label }
        languageSpinner.adapter = createDarkAdapter(langLabels)

        val savedLang = prefs.getString("selected_lang", rust.getSelectedLanguage()) ?: "auto"
        rust.onLanguageSelected(savedLang)
        voiceController.preloadLanguage(savedLang)

        val initialLangIdx = languages.indexOfFirst { it.code == savedLang }.coerceAtLeast(0)
        languageSpinner.setSelection(initialLangIdx, false)

        languageSpinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                val chosen = languages[position]
                voiceController.preloadLanguage(chosen.code)
                prefs.edit().putString("selected_lang", chosen.code).apply()
                thread { rust.onLanguageSelected(chosen.code) }
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }

        // 2. Travel Mode Dropdown (Car / Bike / Foot) + Persistence
        val travelModes = listOf(
            "driving" to "Car (Driving)",
            "bike" to "Bike (Cycling)",
            "foot" to "Foot (Walking)"
        )
        travelModeSpinner.adapter = createDarkAdapter(travelModes.map { it.second })

        val savedMode = prefs.getString("travel_mode", rust.getTravelMode()) ?: "driving"
        rust.onTravelModeSelected(savedMode)

        val initialModeIdx = travelModes.indexOfFirst { it.first == savedMode }.coerceAtLeast(0)
        travelModeSpinner.setSelection(initialModeIdx, false)

        travelModeSpinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(parent: AdapterView<*>?, view: View?, position: Int, id: Long) {
                val chosenMode = travelModes[position].first
                prefs.edit().putString("travel_mode", chosenMode).apply()
                thread { rust.onTravelModeSelected(chosenMode) }
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }

        // 3. Avoid Paid Motorways (Tolls / Vignette) + Persistence
        val savedAvoidTolls = prefs.getBoolean("avoid_tolls", rust.getAvoidTolls())
        avoidTollsCheckbox.isChecked = savedAvoidTolls
        rust.onAvoidTollsChanged(savedAvoidTolls)

        avoidTollsCheckbox.setOnCheckedChangeListener { _, isChecked ->
            prefs.edit().putBoolean("avoid_tolls", isChecked).apply()
            thread { rust.onAvoidTollsChanged(isChecked) }
        }
    }

    private fun createDarkAdapter(items: List<String>): ArrayAdapter<String> {
        val adapter = object : ArrayAdapter<String>(
            activity,
            android.R.layout.simple_spinner_item,
            items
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
        return adapter
    }
}
