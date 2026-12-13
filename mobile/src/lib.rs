//! YA! Box on Android: the activity starts here and runs the same app as the desktop.
//! Build the APK with packaging/android/build-apk.sh (cargo-apk; it builds the engine first).
//! iOS and iPadOS use the `YABox` program itself, packaged as an app bundle
//! (packaging/ios/build-ipa.sh).

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    if let Err(e) = yabox::run_android(app) {
        eprintln!("YA! Box: {e}");
    }
}
