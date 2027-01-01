import java.security.KeyStore
import java.security.MessageDigest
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
    compileSdk = 36

    defaultConfig {
        applicationId = "app.writiq"
        minSdk = 26
        targetSdk = 35
        // 0.2.4 (6) is the published APK; 7 was used for a local Play bundle.
        versionCode = 8
        versionName = "0.2.5"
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
        // Every build type uses Writiq's approved key or none at all: see AGENTS.md. Packaging stops
        // in verifySigningIdentity below when the key is missing or is not the approved one.
        val approved = signingConfigs.findByName("release")
        debug { signingConfig = approved }
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            signingConfig = approved
        }
        create("preview") {
            initWith(getByName("release"))
            applicationIdSuffix = ".preview"
            matchingFallbacks += listOf("release")
        }
        // Google Play: updates come from the store, and Live Suggestions is available.
        create("play") {
            initWith(getByName("release"))
            matchingFallbacks += listOf("release")
        }
    }

    // Live Suggestions needs an Accessibility service. Play Protect blocks web installs that declare
    // one, so it is compiled only into the Preview and Play builds, never the public APK.
    listOf("preview", "play").forEach { name ->
        sourceSets.getByName(name) {
            java.srcDir("src/live/java")
            res.srcDir("src/live/res")
            manifest.srcFile("src/live/AndroidManifest.xml")
        }
        sourceSets.getByName("test${name.replaceFirstChar(Char::uppercase)}").java.srcDir("src/testLive/java")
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

androidComponents.beforeVariants(androidComponents.selector().withBuildType("play")) {
    (it as com.android.build.api.variant.GeneratesApkBuilder).targetSdk = 36
}

/** The SHA-256 of the certificate on every published Writiq APK. Android only accepts updates signed with it. */
val approvedCertificate = "04bf30e7a34a3546fb30c591c4dc3a80ca09126530fba7bc3807180d606c1524"

val verifySigningIdentity = tasks.register("verifySigningIdentity") {
    description = "Stops packaging unless Writiq's approved Android signing key is configured."
    val config = android.signingConfigs.findByName("release")
    val store = config?.storeFile
    val type = config?.storeType ?: KeyStore.getDefaultType()
    val password = config?.storePassword
    val alias = config?.keyAlias
    val expected = approvedCertificate
    doLast {
        if (store == null) {
            throw GradleException(
                "Writiq's approved Android signing key is not available, so no APK or bundle was made. " +
                    "Set WRITIQ_SIGNING_DIR or WRITIQ_KEYSTORE; do not create another key (see AGENTS.md).",
            )
        }
        val keys = KeyStore.getInstance(type)
        store.inputStream().use { keys.load(it, password?.toCharArray()) }
        val certificate = keys.getCertificate(alias) ?: throw GradleException("The signing key store has no entry for the configured alias.")
        val actual = MessageDigest.getInstance("SHA-256").digest(certificate.encoded).joinToString("") { "%02x".format(it) }
        if (actual != expected) {
            throw GradleException("The configured key is not Writiq's approved Android key (certificate SHA-256 $actual). Nothing was signed.")
        }
    }
}
// Covers package<Variant>, package<Variant>Bundle and sign<Variant>Bundle.
tasks.matching { it.name.matches(Regex("(package|sign)(Debug|Release|Preview|Play)(Bundle)?")) }.configureEach {
    dependsOn(verifySigningIdentity)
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
