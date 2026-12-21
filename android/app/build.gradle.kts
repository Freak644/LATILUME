plugins {
    id("com.android.application") version "9.2.0"
}

android {
    namespace = "org.latilume.app"
    compileSdk = 37
    defaultConfig {
        applicationId = "org.latilume.app"
        minSdk = 30
        targetSdk = 37
        versionCode = 3
        versionName = "0.3.0"
    }
}

dependencies {
    testImplementation("junit:junit:4.13.2")
}
