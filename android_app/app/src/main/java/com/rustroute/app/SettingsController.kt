package com.rustroute.app

import android.app.Activity
import android.graphics.Color
import android.view.View
import android.view.ViewGroup
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.LinearLayout
import android.widget.Spinner
import android.widget.TextView
import uniffi.nav_core.NavigationEngine

class SettingsController(
    activity: Activity,
    private val rust: NavigationEngine,
    private val voiceController: VoiceController
) {
    init {
        val settingsPanel = activity.findViewById<LinearLayout>(R.id.settingsPanel)
        val settingsButton = activity.findViewById<Button>(R.id.settingsButton)
        val languageSpinner = activity.findViewById<Spinner>(R.id.languageSpinner)

        settingsButton.setOnClickListener {
            val isOpen = rust.onSettingsClicked()
            settingsPanel.visibility = if (isOpen) View.VISIBLE else View.GONE
        }

        val languages = rust.getAvailableLanguages()
        val labels = languages.map { it.label }

        val adapter = object : ArrayAdapter<String>(
            activity,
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
                voiceController.preloadLanguage(chosen.code)
            }

            override fun onNothingSelected(parent: AdapterView<*>?) {}
        }
    }
}
