//! What differs between desktop and Android: where saves go, whether the
//! player has a touch screen, whether motion starts reduced, and vibration.
//!
//! This is the only file that checks for Android. Everything else asks
//! here, so the rest of the game builds the same way for both.

use std::path::{Path, PathBuf};

#[cfg_attr(target_os = "android", allow(dead_code))]
const APP_DIR: &str = "tessera";

/// The folder for the game's files, or `None` when none can be found.
#[cfg(not(target_os = "android"))]
pub fn data_dir() -> Option<PathBuf> {
    data_dir_from(|key| std::env::var(key).ok())
}

/// The app's internal storage (`Context.getFilesDir()`). It is private to
/// the app, needs no permission and is removed with it.
#[cfg(target_os = "android")]
pub fn data_dir() -> Option<PathBuf> {
    android::files_dir()
}

/// The desktop folder, with the environment lookup passed in so it can be
/// tested.
///
/// - `$XDG_DATA_HOME/tessera` when that is an absolute path
/// - otherwise `~/Library/Application Support/tessera` on macOS,
///   `%APPDATA%\tessera` on Windows, `~/.local/share/tessera` elsewhere
#[cfg_attr(target_os = "android", allow(dead_code))]
pub fn data_dir_from(env: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let non_empty = |key: &str| env(key).filter(|v| !v.is_empty());
    let base = if let Some(xdg) = non_empty("XDG_DATA_HOME").filter(|v| Path::new(v).is_absolute())
    {
        PathBuf::from(xdg)
    } else if cfg!(target_os = "windows") {
        PathBuf::from(non_empty("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(non_empty("HOME")?).join("Library/Application Support")
    } else {
        PathBuf::from(non_empty("HOME")?).join(".local/share")
    };
    Some(base.join(APP_DIR))
}

/// Whether to read touches, lift the dragged piece above the finger and show the
/// on-screen pause button. Desktop plays with the mouse, even on a touch screen.
pub fn is_touch_device() -> bool {
    cfg!(target_os = "android")
}

/// How many of macroquad's touch pixels make one density-independent
/// pixel (Android's dp, about 1/160 inch), so gestures feel the same size
/// on every screen.
///
/// On Android miniquad reports physical pixels, so this is the display
/// density. On desktop macroquad already divides by the DPI scale.
#[cfg(not(target_os = "android"))]
pub fn touch_px_per_dp() -> f32 {
    1.0
}

/// Read once and kept, since the layout asks every frame.
#[cfg(target_os = "android")]
pub fn touch_px_per_dp() -> f32 {
    static DENSITY: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *DENSITY.get_or_init(|| android::density().filter(|d| *d > 0.0).unwrap_or(1.0))
}

/// Leave from the title screen. Desktop quits; returns true when the caller should end
/// the main loop.
#[cfg(not(target_os = "android"))]
pub fn leave() -> bool {
    true
}

/// On Android the app goes to the background instead, as Android 12+ does for back on
/// a launcher's activity. Ending the loop wouldn't finish the activity: it would sit
/// there black until the system killed it.
#[cfg(target_os = "android")]
pub fn leave() -> bool {
    android::move_to_back();
    false
}

/// A short buzz. Desktop has nothing to buzz.
#[cfg(not(target_os = "android"))]
pub fn vibrate(_: crate::haptics::Buzz) {}

#[cfg(target_os = "android")]
pub fn vibrate(b: crate::haptics::Buzz) {
    use crate::haptics::Buzz;
    // `VibrationEffect`'s predefined effects (API 29+), and a one-shot length in ms for
    // older phones.
    let (effect, ms) = match b {
        Buzz::Tick => (2, 12),   // EFFECT_TICK
        Buzz::Click => (5, 30),  // EFFECT_HEAVY_CLICK
        Buzz::Double => (1, 60), // EFFECT_DOUBLE_CLICK
    };
    android::vibrate(effect, ms);
}

/// Reduced motion before the player has chosen. On Android it follows
/// the system's "Remove animations" setting; desktop starts with motion.
#[cfg(not(target_os = "android"))]
pub fn reduced_motion_default() -> bool {
    false
}

#[cfg(target_os = "android")]
pub fn reduced_motion_default() -> bool {
    android::animations_off()
}

/// Calls into the Java activity that miniquad starts, on the game thread, which
/// `attach_jni_env` attaches to the VM. Most run once at startup; `vibrate` runs
/// during play, so it frees its local references as it goes.
#[cfg(target_os = "android")]
mod android {
    use std::path::PathBuf;

    use macroquad::miniquad::native::android::{attach_jni_env, ndk_sys, ACTIVITY};
    use macroquad::miniquad::{call_object_method, get_utf_str};

    /// Clear a pending Java exception, so a failed call is just `None`.
    unsafe fn threw(env: *mut ndk_sys::JNIEnv) -> bool {
        if (**env).ExceptionCheck.unwrap()(env) != 0 {
            (**env).ExceptionClear.unwrap()(env);
            true
        } else {
            false
        }
    }

    pub fn files_dir() -> Option<PathBuf> {
        // SAFETY: ACTIVITY is the global ref miniquad made at startup, and
        // every object is checked for null before it is used.
        unsafe {
            let env = attach_jni_env();
            let dir = call_object_method!(env, ACTIVITY, "getFilesDir", "()Ljava/io/File;");
            if threw(env) || dir.is_null() {
                return None;
            }
            let path = call_object_method!(env, dir, "getAbsolutePath", "()Ljava/lang/String;");
            if threw(env) || path.is_null() {
                return None;
            }
            Some(PathBuf::from(get_utf_str!(env, path)))
        }
    }

    /// `getResources().getDisplayMetrics().density`.
    pub fn density() -> Option<f32> {
        // SAFETY: as in `files_dir`.
        unsafe {
            let env = attach_jni_env();
            let res = call_object_method!(
                env,
                ACTIVITY,
                "getResources",
                "()Landroid/content/res/Resources;"
            );
            if threw(env) || res.is_null() {
                return None;
            }
            let metrics = call_object_method!(
                env,
                res,
                "getDisplayMetrics",
                "()Landroid/util/DisplayMetrics;"
            );
            if threw(env) || metrics.is_null() {
                return None;
            }
            let class = (**env).GetObjectClass.unwrap()(env, metrics);
            let field = (**env).GetFieldID.unwrap()(env, class, c"density".as_ptr(), c"F".as_ptr());
            if threw(env) || field.is_null() {
                return None;
            }
            Some((**env).GetFloatField.unwrap()(env, metrics, field))
        }
    }

    /// `moveTaskToBack(true)`: the app goes to the background, as the home button does.
    pub fn move_to_back() {
        // SAFETY: as in `files_dir`.
        unsafe {
            let env = attach_jni_env();
            let class = (**env).GetObjectClass.unwrap()(env, ACTIVITY);
            let method = (**env).GetMethodID.unwrap()(
                env,
                class,
                c"moveTaskToBack".as_ptr(),
                c"(Z)Z".as_ptr(),
            );
            if threw(env) || method.is_null() {
                return;
            }
            // A jboolean passes through JNI's C varargs as an int.
            (**env).CallBooleanMethod.unwrap()(env, ACTIVITY, method, 1i32);
            threw(env);
        }
    }

    /// `getSystemService("vibrator").vibrate(effect)`, with `effect` the predefined
    /// `VibrationEffect` `id`, or a one-shot of `ms` where those don't exist (before API
    /// 29). Needs the VIBRATE permission, which the manifest asks for.
    pub fn vibrate(id: i32, ms: i64) {
        // SAFETY: as in `files_dir`. The local frame frees every reference made here,
        // since this thread never returns to Java to free them.
        unsafe {
            let env = attach_jni_env();
            if (**env).PushLocalFrame.unwrap()(env, 16) != 0 {
                threw(env);
                return;
            }
            let name = (**env).NewStringUTF.unwrap()(env, c"vibrator".as_ptr());
            let vibrator = call_object_method!(
                env,
                ACTIVITY,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                name
            );
            let class = (**env).FindClass.unwrap()(env, c"android/os/VibrationEffect".as_ptr());
            if !threw(env) && !vibrator.is_null() && !class.is_null() {
                let static_method = |name: &std::ffi::CStr, sig: &std::ffi::CStr| {
                    let m =
                        (**env).GetStaticMethodID.unwrap()(env, class, name.as_ptr(), sig.as_ptr());
                    if threw(env) {
                        std::ptr::null_mut()
                    } else {
                        m
                    }
                };
                let predefined =
                    static_method(c"createPredefined", c"(I)Landroid/os/VibrationEffect;");
                let effect = if !predefined.is_null() {
                    (**env).CallStaticObjectMethod.unwrap()(env, class, predefined, id)
                } else {
                    let one_shot =
                        static_method(c"createOneShot", c"(JI)Landroid/os/VibrationEffect;");
                    if one_shot.is_null() {
                        std::ptr::null_mut()
                    } else {
                        // DEFAULT_AMPLITUDE
                        (**env).CallStaticObjectMethod.unwrap()(env, class, one_shot, ms, -1i32)
                    }
                };
                if !threw(env) && !effect.is_null() {
                    macroquad::miniquad::call_void_method!(
                        env,
                        vibrator,
                        "vibrate",
                        "(Landroid/os/VibrationEffect;)V",
                        effect
                    );
                    threw(env);
                }
            }
            (**env).PopLocalFrame.unwrap()(env, std::ptr::null_mut());
        }
    }

    /// Whether "Remove animations" is on, which sets the animator
    /// duration scale to 0.
    pub fn animations_off() -> bool {
        // SAFETY: as in `files_dir`.
        unsafe {
            let env = attach_jni_env();
            let resolver = call_object_method!(
                env,
                ACTIVITY,
                "getContentResolver",
                "()Landroid/content/ContentResolver;"
            );
            if threw(env) || resolver.is_null() {
                return false;
            }
            let class =
                (**env).FindClass.unwrap()(env, c"android/provider/Settings$Global".as_ptr());
            if threw(env) || class.is_null() {
                return false;
            }
            let method = (**env).GetStaticMethodID.unwrap()(
                env,
                class,
                c"getFloat".as_ptr(),
                c"(Landroid/content/ContentResolver;Ljava/lang/String;F)F".as_ptr(),
            );
            if threw(env) || method.is_null() {
                return false;
            }
            let name = (**env).NewStringUTF.unwrap()(env, c"animator_duration_scale".as_ptr());
            // A float passes through JNI's C varargs as a double.
            let scale =
                (**env).CallStaticFloatMethod.unwrap()(env, class, method, resolver, name, 1.0f64);
            !threw(env) && scale == 0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env<'a>(vars: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |key| {
            vars.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v.to_string())
        }
    }

    #[test]
    fn xdg_data_home_wins_when_absolute() {
        let dir = data_dir_from(env(&[("XDG_DATA_HOME", "/data"), ("HOME", "/home/a")]));
        assert_eq!(dir, Some(PathBuf::from("/data/tessera")));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_relative_or_empty_xdg_falls_back_to_home() {
        for xdg in ["data", ""] {
            let dir = data_dir_from(env(&[("XDG_DATA_HOME", xdg), ("HOME", "/home/a")]));
            assert_eq!(dir, Some(PathBuf::from("/home/a/.local/share/tessera")));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn no_home_means_no_folder() {
        assert_eq!(data_dir_from(env(&[])), None);
    }
}
