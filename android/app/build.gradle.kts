import java.util.Properties
import javax.inject.Inject
import org.gradle.process.ExecOperations

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

// ---------------------------------------------------------------------------
// Release signing (Play upload key). The key and its passwords never go into
// git. They come from android/keystore.properties (git-ignored; see
// keystore.properties.example) or, for CI, from SUDOKU_UPLOAD_* environment
// variables. Without them, release builds are unsigned (fine for local checks;
// Play rejects them).
// ---------------------------------------------------------------------------

val uploadKey: Map<String, String>? = run {
    val file = rootDir.resolve("keystore.properties")
    val props = Properties().apply { if (file.exists()) file.inputStream().use(::load) }
    fun value(prop: String, env: String): String? =
        System.getenv(env)?.takeIf { it.isNotBlank() } ?: props.getProperty(prop)?.takeIf { it.isNotBlank() }
    val values = mapOf(
        "storeFile" to value("storeFile", "SUDOKU_UPLOAD_STORE_FILE"),
        "storePassword" to value("storePassword", "SUDOKU_UPLOAD_STORE_PASSWORD"),
        "keyAlias" to value("keyAlias", "SUDOKU_UPLOAD_KEY_ALIAS"),
        "keyPassword" to value("keyPassword", "SUDOKU_UPLOAD_KEY_PASSWORD"),
    )
    when {
        values.values.all { it == null } -> null
        values.values.any { it == null } -> error(
            "Release signing is half configured. Missing: " +
                values.filterValues { it == null }.keys.joinToString() +
                " (android/keystore.properties or SUDOKU_UPLOAD_* variables).",
        )
        else -> values.mapValues { it.value!! }
    }
}

// ---------------------------------------------------------------------------
// Play counter address (server/README.md), for example
// https://sudoku-play-counts.example.workers.dev. Not in git: it comes from
// android/play-counts.properties (see play-counts.properties.example) or
// SUDOKU_PLAY_COUNTS_URL. Without it the app has no play counts switch, counts
// nothing and sends nothing.
// ---------------------------------------------------------------------------

val playCountsUrl: String = run {
    val file = rootDir.resolve("play-counts.properties")
    val props = Properties().apply { if (file.exists()) file.inputStream().use(::load) }
    val url = (System.getenv("SUDOKU_PLAY_COUNTS_URL") ?: props.getProperty("url")).orEmpty().trim().trimEnd('/')
    require(url.isEmpty() || Regex("https://[A-Za-z0-9.-]+").matches(url)) {
        "The play counter address must look like https://name.example.workers.dev, without a path."
    }
    url
}

android {
    namespace = "io.github.mariamikv.sudoku"
    // Compose 1.13 requires compiling against Android 37.1 or newer.
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    ndkVersion = libs.versions.ndk.get()

    defaultConfig {
        applicationId = "io.github.mariamikv.sudoku"
        minSdk = 26
        targetSdk = 37
        versionCode = 2
        versionName = "0.2.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        buildConfigField("String", "PLAY_COUNTS_URL", "\"$playCountsUrl\"")
    }

    signingConfigs {
        if (uploadKey != null) {
            create("upload") {
                // A relative path is resolved against android/, where keystore.properties lives.
                storeFile = rootDir.resolve(uploadKey.getValue("storeFile"))
                storePassword = uploadKey.getValue("storePassword")
                keyAlias = uploadKey.getValue("keyAlias")
                keyPassword = uploadKey.getValue("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            signingConfig = signingConfigs.findByName("upload")
            // R8 is off for the MVP. Enabling it needs keep rules for JNA and the UniFFI bindings.
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        jniLibs.keepDebugSymbols += "**/libsudoku_ffi.so"
    }
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.navigation.compose)
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.androidx.datastore.preferences)
    implementation(libs.androidx.core.splashscreen)
    implementation("${libs.jna.get()}@aar")

    debugImplementation(libs.androidx.compose.ui.tooling)
    debugImplementation(libs.androidx.compose.ui.test.manifest)

    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)

    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.test.ext.junit)
    androidTestImplementation(libs.androidx.test.runner)
}

// ---------------------------------------------------------------------------
// Rust core: build libsudoku_ffi.so per ABI (cargo-ndk) and generate the
// Kotlin bindings (uniffi-bindgen). Both outputs are wired in as generated
// sources, so `assembleDebug` / Android Studio "Run" do everything.
// Needs: rustup targets for Android, `cargo install cargo-ndk`.
// ---------------------------------------------------------------------------

val rustCoreDir: File = rootDir.resolve("../core").canonicalFile
val cargoBin: String = run {
    val exe = if (System.getProperty("os.name").startsWith("Windows")) "cargo.exe" else "cargo"
    val home = File(System.getProperty("user.home"), ".cargo/bin/$exe")
    System.getenv("CARGO") ?: if (home.exists()) home.path else exe
}
val rustInputs = fileTree(rustCoreDir) {
    include("**/*.rs", "**/Cargo.toml", "Cargo.lock", "**/uniffi.toml")
    exclude("target/**")
}

abstract class CargoNdkTask @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    @get:InputFiles @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection
    @get:Input abstract val cargo: Property<String>
    @get:Input abstract val profile: Property<String>
    @get:Input abstract val abis: ListProperty<String>
    @get:Input abstract val minSdk: Property<Int>
    @get:Input abstract val ndkDir: Property<String>
    @get:Internal abstract val coreDir: DirectoryProperty
    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun build() {
        val out = outputDir.get().asFile
        out.deleteRecursively()
        exec.exec {
            workingDir = coreDir.get().asFile
            environment("ANDROID_NDK_HOME", ndkDir.get())
            commandLine(
                buildList {
                    add(cargo.get()); add("ndk")
                    abis.get().forEach { add("-t"); add(it) }
                    addAll(listOf("--platform", minSdk.get().toString(), "-o", out.path))
                    addAll(listOf("build", "--profile", profile.get(), "-p", "sudoku-ffi"))
                },
            )
        }
    }
}

abstract class UniffiBindgenTask @Inject constructor(private val exec: ExecOperations) : DefaultTask() {
    @get:InputFiles @get:PathSensitive(PathSensitivity.RELATIVE)
    abstract val sources: ConfigurableFileCollection
    @get:Input abstract val cargo: Property<String>
    @get:Internal abstract val coreDir: DirectoryProperty
    @get:OutputDirectory abstract val outputDir: DirectoryProperty

    @TaskAction
    fun generate() {
        val core = coreDir.get().asFile
        val out = outputDir.get().asFile
        out.deleteRecursively()
        // Bindings come from an unstripped host build; they are identical for every target.
        exec.exec {
            workingDir = core
            commandLine(cargo.get(), "build", "--quiet", "-p", "sudoku-ffi")
        }
        val os = System.getProperty("os.name")
        val lib = when {
            os.startsWith("Windows") -> "sudoku_ffi.dll"
            os.startsWith("Mac") -> "libsudoku_ffi.dylib"
            else -> "libsudoku_ffi.so"
        }
        exec.exec {
            workingDir = core
            commandLine(
                cargo.get(), "run", "--quiet", "-p", "uniffi-bindgen", "--",
                "generate", "--library", core.resolve("target/debug/$lib").path,
                "--language", "kotlin", "--out-dir", out.path, "--no-format",
            )
        }
    }
}

androidComponents {
    val ndkDirectory = sdkComponents.ndkDirectory
    onVariants { variant ->
        val name = variant.name.replaceFirstChar(Char::uppercase)
        val cargoNdk = tasks.register<CargoNdkTask>("cargoNdk$name") {
            group = "rust"
            description = "Builds libsudoku_ffi.so for Android ABIs (${variant.name})."
            sources.from(rustInputs)
            cargo.set(cargoBin)
            // Debug APKs use Rust's fast-compiling dev profile; release uses LTO + size optimisation.
            profile.set(if (variant.buildType == "release") "release" else "dev")
            abis.set(listOf("arm64-v8a", "armeabi-v7a", "x86_64"))
            minSdk.set(26)
            ndkDir.set(ndkDirectory.map { it.asFile.path })
            coreDir.set(rustCoreDir)
        }
        val bindgen = tasks.register<UniffiBindgenTask>("uniffiBindgen$name") {
            group = "rust"
            description = "Generates Kotlin bindings for sudoku-ffi (${variant.name})."
            sources.from(rustInputs)
            cargo.set(cargoBin)
            coreDir.set(rustCoreDir)
        }
        variant.sources.jniLibs?.addGeneratedSourceDirectory(cargoNdk, CargoNdkTask::outputDir)
        variant.sources.kotlin?.addGeneratedSourceDirectory(bindgen, UniffiBindgenTask::outputDir)
    }
}
