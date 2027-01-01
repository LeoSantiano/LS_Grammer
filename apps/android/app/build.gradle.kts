import java.util.Properties

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
}

// CI can supply a keystore through its existing environment variables.
val ciKeystore = providers.environmentVariable("WRITIQ_KEYSTORE").orNull?.takeIf { it.isNotBlank() }
val signingDirOverride = providers.environmentVariable("WRITIQ_SIGNING_DIR").orNull?.takeIf { it.isNotBlank() }
val signingDir = signingDirOverride?.let { rootProject.file(it) }
    ?: rootProject.file("../../../.signing")
val localKeystore = signingDir.resolve("android-release.p12")
val passwordFile = signingDir.resolve("passwords.env")
val localSigning = ciKeystore == null &&
    (signingDirOverride != null || localKeystore.isFile || passwordFile.isFile)
val keystore = ciKeystore?.let { file(it) } ?: localKeystore.takeIf { localSigning }
val localPassword = if (localSigning) {
    require(localKeystore.isFile) { "Android keystore missing from the shared signing folder." }
    val passwordLocation = layout.file(providers.provider { passwordFile }).get()
    val passwords = providers.fileContents(passwordLocation).asText.orNull
        ?: error("passwords.env missing from the shared signing folder.")
    Properties().apply { load(passwords.reader()) }
        .getProperty("WRITIQ_ANDROID_STORE_PASSWORD")?.takeIf { it.isNotBlank() }
        ?: error("WRITIQ_ANDROID_STORE_PASSWORD missing from passwords.env.")
} else {
    null
}

android {
    namespace = "app.writiq"
    compileSdk = 35

    defaultConfig {
        applicationId = "app.writiq"
        minSdk = 26
        targetSdk = 35
        versionCode = 4
        versionName = "0.2.2"
        // 32-bit Arm covers Android Go and older budget phones; it ships without local AI.
        ndk { abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64") }
    }

    signingConfigs {
        if (keystore != null) {
            create("release") {
                storeFile = keystore
                if (localSigning) {
                    storeType = "PKCS12"
                    storePassword = localPassword
                    keyAlias = "writiq-android"
                    keyPassword = localPassword
                } else {
                    storePassword = providers.environmentVariable("WRITIQ_KEYSTORE_PASSWORD").orNull
                    keyAlias = providers.environmentVariable("WRITIQ_KEY_ALIAS").orNull
                    keyPassword = providers.environmentVariable("WRITIQ_KEY_PASSWORD").orNull
                }
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            // Without the release key (local builds, forks) the APK is signed with the debug key so
            // it still installs for testing. Store releases are always signed with the release key.
            signingConfig = signingConfigs.getByName(if (keystore != null) "release" else "debug")
        }
        create("preview") {
            initWith(getByName("release"))
            applicationIdSuffix = ".preview"
            matchingFallbacks += listOf("release")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    buildFeatures { compose = true }
    packaging { jniLibs { useLegacyPackaging = false } }
    testOptions {
        unitTests.all {
            it.testLogging {
                events("failed")
                exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL
            }
        }
    }
}

dependencies {
    val composeBom = platform("androidx.compose:compose-bom:2024.12.01")
    implementation(composeBom)
    implementation("androidx.core:core-ktx:1.15.0")
    implementation("androidx.activity:activity-compose:1.9.3")
    implementation("androidx.lifecycle:lifecycle-runtime-ktx:2.8.7")
    implementation("androidx.lifecycle:lifecycle-viewmodel-compose:2.8.7")
    implementation("androidx.lifecycle:lifecycle-runtime-compose:2.8.7")
    implementation("androidx.compose.ui:ui")
    implementation("androidx.compose.foundation:foundation")
    implementation("androidx.compose.material3:material3")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.9.0")
    testImplementation("junit:junit:4.13.2")
}
