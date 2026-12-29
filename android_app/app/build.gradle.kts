plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.rustroute.app"
    compileSdk = 34

    defaultConfig {
        applicationId = "com.rustroute.app"
        minSdk = 24
        targetSdk = 34
        versionCode = 1
        versionName = "1.0"
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
    implementation("androidx.appcompat:appcompat:1.7.0")
    implementation("com.google.android.material:material:1.12.0")
    
    // MapLibre & Google Play Location Services for fast GPS
    implementation("org.maplibre.gl:android-sdk:11.5.1")
    implementation("com.google.android.gms:play-services-location:21.3.0")
    
    // Required for Rust UniFFI bridge
    implementation("net.java.dev.jna:jna:5.14.0@aar")
}
