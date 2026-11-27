#![allow(non_snake_case)]
pub mod gles3;
pub mod ir;
pub mod jni;
pub mod math;
pub mod smart;
pub mod ui;

#[cfg(test)]
mod tests;

use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use gles3::GlRenderer;
use ir::database::RemoteKey;
use jni::{jboolean, jfloat, jfloatArray, jint, jintArray, jobject, jstring, JNIEnv, JavaVM};
use smart::WorkerMsg;
use ui::UiState;

struct AppCtx {
    ui: UiState,
    gl: Option<GlRenderer>,
}

static APP: OnceLock<Mutex<AppCtx>> = OnceLock::new();

fn app_mutex(save_dir: Option<String>) -> &'static Mutex<AppCtx> {
    APP.get_or_init(|| {
        Mutex::new(AppCtx {
            ui: UiState::new(save_dir.unwrap_or_default()),
            gl: None,
        })
    })
}

#[no_mangle]
pub extern "C" fn JNI_OnLoad(vm: *mut JavaVM, _reserved: *mut c_void) -> jint {
    unsafe {
        jni::register_vm(vm);
    }
    jni::log_info("libkuro_remote / libc4_remote loaded");
    0x00010006
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeInit(
    env: *mut JNIEnv,
    obj: jobject,
    save_dir: jstring,
    has_ir: jboolean,
    freq_min: jint,
    freq_max: jint,
    density: jfloat,
    top_inset: jfloat,
    bot_inset: jfloat,
) {
    jni::register_bridge(env, obj);
    let dir = jni::jstr_to_string(env, save_dir);
    let mut guard = app_mutex(Some(dir)).lock().unwrap();
    guard.ui.ir.has_hw_ir = has_ir != 0;
    guard.ui.ir.hw_carrier_min = freq_min;
    guard.ui.ir.hw_carrier_max = freq_max;
    guard.ui.density = density.max(1.0);
    guard.ui.top_inset = top_inset;
    guard.ui.bottom_inset = bot_inset;
    if !guard.ui.ir.has_hw_ir {
        guard.ui.control_mode = ui::ControlMode::WifiSmart;
        guard.ui.accent_mix_spring.snap(0.0);
        guard.ui.smart.send(WorkerMsg::ScanLan);
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeSetInsets(
    _env: *mut JNIEnv,
    _obj: jobject,
    top_inset: jfloat,
    bot_inset: jfloat,
) {
    if let Some(m) = APP.get() {
        if let Ok(mut g) = m.lock() {
            g.ui.top_inset = top_inset;
            g.ui.bottom_inset = bot_inset;
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeOnSurfaceCreated(
    env: *mut JNIEnv,
    obj: jobject,
    tex_static: jint,
    tex_dyn: jint,
) {
    jni::register_bridge(env, obj);
    let mut g = app_mutex(None).lock().unwrap();
    let mut gl = GlRenderer::new();
    if let Some(ref mut r) = gl {
        r.tex_static = tex_static as u32;
        r.tex_dyn = tex_dyn as u32;
    }
    g.gl = gl;
    g.ui.atlas.clear_dynamic();
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeOnSurfaceChanged(
    _env: *mut JNIEnv,
    _obj: jobject,
    width: jint,
    height: jint,
) {
    let mut g = app_mutex(None).lock().unwrap();
    g.ui.width = width.max(1) as f32;
    g.ui.height = height.max(1) as f32;
    if let Some(ref mut r) = g.gl {
        r.set_viewport(width, height);
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeRegisterAtlas(
    env: *mut JNIEnv,
    _obj: jobject,
    ids_arr: jintArray,
    coords_arr: jfloatArray,
) {
    let n_ids = ((**env).GetArrayLength)(env, ids_arr) as usize;
    let n_coords = ((**env).GetArrayLength)(env, coords_arr) as usize;
    if n_ids == 0 || n_coords < n_ids * 6 {
        return;
    }
    let ids_ptr = ((**env).GetIntArrayElements)(env, ids_arr, std::ptr::null_mut());
    let coords_ptr = ((**env).GetFloatArrayElements)(env, coords_arr, std::ptr::null_mut());
    if !ids_ptr.is_null() && !coords_ptr.is_null() {
        let ids = std::slice::from_raw_parts(ids_ptr, n_ids);
        let coords = std::slice::from_raw_parts(coords_ptr, n_coords);
        if let Ok(mut g) = app_mutex(None).lock() {
            for (i, &id) in ids.iter().enumerate() {
                let c = &coords[i * 6..i * 6 + 6];
                g.ui.atlas
                    .register_entry(id as usize, c[0], c[1], c[2], c[3], c[4], c[5]);
            }
        }
    }
    if !ids_ptr.is_null() {
        ((**env).ReleaseIntArrayElements)(env, ids_arr, ids_ptr, 2);
    }
    if !coords_ptr.is_null() {
        ((**env).ReleaseFloatArrayElements)(env, coords_arr, coords_ptr, 2);
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeOnDrawFrame(
    _env: *mut JNIEnv,
    _obj: jobject,
) -> jboolean {
    let mut g = app_mutex(None).lock().unwrap();
    let AppCtx { ui, gl } = &mut *g;
    if let Some(ref mut r) = gl {
        let anim = ui.step_and_draw(r);
        if anim { 1 } else { 0 }
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeOnTouch(
    _env: *mut JNIEnv,
    _obj: jobject,
    action: jint,
    x: jfloat,
    y: jfloat,
    pointer_count: jint,
) {
    if let Some(m) = APP.get() {
        if let Ok(mut g) = m.lock() {
            g.ui.on_touch(action, x, y, pointer_count);
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeOnVolumeKey(
    _env: *mut JNIEnv,
    _obj: jobject,
    up: jboolean,
) {
    if let Some(m) = APP.get() {
        if let Ok(mut g) = m.lock() {
            g.ui.trigger_key(if up != 0 {
                RemoteKey::VolUp
            } else {
                RemoteKey::VolDown
            });
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeSubmitText(
    env: *mut JNIEnv,
    _obj: jobject,
    text: jstring,
) {
    let s = jni::jstr_to_string(env, text);
    if s.is_empty() {
        return;
    }
    if let Some(m) = APP.get() {
        if let Ok(mut g) = m.lock() {
            g.ui.smart.send(WorkerMsg::SendText(s.clone()));
            g.ui.show_toast(format!("Đã gửi: {}", s));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeSubmitPin(
    env: *mut JNIEnv,
    _obj: jobject,
    pin: jstring,
) {
    let p = jni::jstr_to_string(env, pin);
    if p.is_empty() {
        return;
    }
    if let Some(m) = APP.get() {
        if let Ok(g) = m.lock() {
            g.ui.smart.send(WorkerMsg::SubmitPin(p));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_c4_tvremote_MainActivity_nativeAddManualTv(
    env: *mut JNIEnv,
    _obj: jobject,
    ip: jstring,
    kind_idx: jint,
    name: jstring,
) {
    let ip_s = jni::jstr_to_string(env, ip);
    let name_s = jni::jstr_to_string(env, name);
    if ip_s.trim().is_empty() {
        return;
    }
    if let Some(m) = APP.get() {
        if let Ok(mut g) = m.lock() {
            g.ui.add_manual_tv(ip_s.trim().to_string(), kind_idx, name_s);
        }
    }
}
