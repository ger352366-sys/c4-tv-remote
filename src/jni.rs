#![allow(dead_code, non_snake_case, non_camel_case_types)]
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::Once;

pub type jboolean = u8;
pub type jbyte = i8;
pub type jchar = u16;
pub type jshort = i16;
pub type jint = i32;
pub type jlong = i64;
pub type jfloat = f32;
pub type jdouble = f64;
pub type jsize = jint;

pub type jobject = *mut c_void;
pub type jclass = jobject;
pub type jstring = jobject;
pub type jarray = jobject;
pub type jbooleanArray = jarray;
pub type jbyteArray = jarray;
pub type jintArray = jarray;
pub type jfloatArray = jarray;
pub type jthrowable = jobject;
pub type jmethodID = *mut c_void;
pub type jfieldID = *mut c_void;

pub type JNIEnv = *const JNINativeInterface;
pub type JavaVM = *const JNIInvokeInterface;

#[repr(C)]
pub struct JNIInvokeInterface {
    pub reserved0: *mut c_void,
    pub reserved1: *mut c_void,
    pub reserved2: *mut c_void,
    pub DestroyJavaVM: unsafe extern "C" fn(*mut JavaVM) -> jint,
    pub AttachCurrentThread: unsafe extern "C" fn(*mut JavaVM, *mut *mut JNIEnv, *mut c_void) -> jint,
    pub DetachCurrentThread: unsafe extern "C" fn(*mut JavaVM) -> jint,
    pub GetEnv: unsafe extern "C" fn(*mut JavaVM, *mut *mut c_void, jint) -> jint,
    pub AttachCurrentThreadAsDaemon: unsafe extern "C" fn(*mut JavaVM, *mut *mut JNIEnv, *mut c_void) -> jint,
}

#[repr(C)]
pub struct JNINativeInterface {
    pub reserved0: *mut c_void,
    pub reserved1: *mut c_void,
    pub reserved2: *mut c_void,
    pub reserved3: *mut c_void,
    pub GetVersion: unsafe extern "C" fn(*mut JNIEnv) -> jint,
    pub DefineClass: *mut c_void,
    pub FindClass: unsafe extern "C" fn(*mut JNIEnv, *const c_char) -> jclass,
    pub FromReflectedMethod: *mut c_void,
    pub FromReflectedField: *mut c_void,
    pub ToReflectedMethod: *mut c_void,
    pub GetSuperclass: *mut c_void,
    pub IsAssignableFrom: *mut c_void,
    pub ToReflectedField: *mut c_void,
    pub Throw: *mut c_void,
    pub ThrowNew: *mut c_void,
    pub ExceptionOccurred: *mut c_void,
    pub ExceptionDescribe: *mut c_void,
    pub ExceptionClear: unsafe extern "C" fn(*mut JNIEnv),
    pub FatalError: *mut c_void,
    pub PushLocalFrame: unsafe extern "C" fn(*mut JNIEnv, jint) -> jint,
    pub PopLocalFrame: unsafe extern "C" fn(*mut JNIEnv, jobject) -> jobject,
    pub NewGlobalRef: unsafe extern "C" fn(*mut JNIEnv, jobject) -> jobject,
    pub DeleteGlobalRef: unsafe extern "C" fn(*mut JNIEnv, jobject),
    pub DeleteLocalRef: unsafe extern "C" fn(*mut JNIEnv, jobject),
    pub IsSameObject: *mut c_void,
    pub NewLocalRef: *mut c_void,
    pub EnsureLocalCapacity: *mut c_void,
    pub AllocObject: *mut c_void,
    pub NewObject: *mut c_void,
    pub NewObjectV: *mut c_void,
    pub NewObjectA: *mut c_void,
    pub GetObjectClass: unsafe extern "C" fn(*mut JNIEnv, jobject) -> jclass,
    pub IsInstanceOf: *mut c_void,
    pub GetMethodID: unsafe extern "C" fn(*mut JNIEnv, jclass, *const c_char, *const c_char) -> jmethodID,
    pub CallObjectMethod: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, ...) -> jobject,
    pub CallObjectMethodV: *mut c_void,
    pub CallObjectMethodA: *mut c_void,
    pub CallBooleanMethod: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, ...) -> jboolean,
    pub CallBooleanMethodV: *mut c_void,
    pub CallBooleanMethodA: *mut c_void,
    pub CallByteMethod: *mut c_void,
    pub CallByteMethodV: *mut c_void,
    pub CallByteMethodA: *mut c_void,
    pub CallCharMethod: *mut c_void,
    pub CallCharMethodV: *mut c_void,
    pub CallCharMethodA: *mut c_void,
    pub CallShortMethod: *mut c_void,
    pub CallShortMethodV: *mut c_void,
    pub CallShortMethodA: *mut c_void,
    pub CallIntMethod: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, ...) -> jint,
    pub CallIntMethodV: *mut c_void,
    pub CallIntMethodA: *mut c_void,
    pub CallLongMethod: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, ...) -> jlong,
    pub CallLongMethodV: *mut c_void,
    pub CallLongMethodA: *mut c_void,
    pub CallFloatMethod: *mut c_void,
    pub CallFloatMethodV: *mut c_void,
    pub CallFloatMethodA: *mut c_void,
    pub CallDoubleMethod: *mut c_void,
    pub CallDoubleMethodV: *mut c_void,
    pub CallDoubleMethodA: *mut c_void,
    pub CallVoidMethod: unsafe extern "C" fn(*mut JNIEnv, jobject, jmethodID, ...),
    pub CallVoidMethodV: *mut c_void,
    pub CallVoidMethodA: *mut c_void,
    // Nonvirtual (10 * 3 = 30)
    pub _nv: [*mut c_void; 30],
    pub GetFieldID: *mut c_void,
    pub _gf: [*mut c_void; 9],
    pub _sf: [*mut c_void; 9],
    pub GetStaticMethodID: *mut c_void,
    pub _cs: [*mut c_void; 30],
    pub GetStaticFieldID: *mut c_void,
    pub _gsf: [*mut c_void; 9],
    pub _ssf: [*mut c_void; 9],
    pub NewString: *mut c_void,
    pub GetStringLength: *mut c_void,
    pub GetStringChars: *mut c_void,
    pub ReleaseStringChars: *mut c_void,
    pub NewStringUTF: unsafe extern "C" fn(*mut JNIEnv, *const c_char) -> jstring,
    pub GetStringUTFLength: unsafe extern "C" fn(*mut JNIEnv, jstring) -> jsize,
    pub GetStringUTFChars: unsafe extern "C" fn(*mut JNIEnv, jstring, *mut jboolean) -> *const c_char,
    pub ReleaseStringUTFChars: unsafe extern "C" fn(*mut JNIEnv, jstring, *const c_char),
    pub GetArrayLength: unsafe extern "C" fn(*mut JNIEnv, jarray) -> jsize,
    pub NewObjectArray: *mut c_void,
    pub GetObjectArrayElement: *mut c_void,
    pub SetObjectArrayElement: *mut c_void,
    pub NewBooleanArray: *mut c_void,
    pub NewByteArray: unsafe extern "C" fn(*mut JNIEnv, jsize) -> jbyteArray,
    pub NewCharArray: *mut c_void,
    pub NewShortArray: *mut c_void,
    pub NewIntArray: unsafe extern "C" fn(*mut JNIEnv, jsize) -> jintArray,
    pub NewLongArray: *mut c_void,
    pub NewFloatArray: *mut c_void,
    pub NewDoubleArray: *mut c_void,
    pub GetBooleanArrayElements: *mut c_void,
    pub GetByteArrayElements: *mut c_void,
    pub GetCharArrayElements: *mut c_void,
    pub GetShortArrayElements: *mut c_void,
    pub GetIntArrayElements: unsafe extern "C" fn(*mut JNIEnv, jintArray, *mut jboolean) -> *mut jint,
    pub GetLongArrayElements: *mut c_void,
    pub GetFloatArrayElements: unsafe extern "C" fn(*mut JNIEnv, jfloatArray, *mut jboolean) -> *mut jfloat,
    pub GetDoubleArrayElements: *mut c_void,
    pub ReleaseBooleanArrayElements: *mut c_void,
    pub ReleaseByteArrayElements: *mut c_void,
    pub ReleaseCharArrayElements: *mut c_void,
    pub ReleaseShortArrayElements: *mut c_void,
    pub ReleaseIntArrayElements: unsafe extern "C" fn(*mut JNIEnv, jintArray, *mut jint, jint),
    pub ReleaseLongArrayElements: *mut c_void,
    pub ReleaseFloatArrayElements: unsafe extern "C" fn(*mut JNIEnv, jfloatArray, *mut jfloat, jint),
    pub ReleaseDoubleArrayElements: *mut c_void,
    pub GetBooleanArrayRegion: *mut c_void,
    pub GetByteArrayRegion: unsafe extern "C" fn(*mut JNIEnv, jbyteArray, jsize, jsize, *mut jbyte),
    pub GetCharArrayRegion: *mut c_void,
    pub GetShortArrayRegion: *mut c_void,
    pub GetIntArrayRegion: *mut c_void,
    pub GetLongArrayRegion: *mut c_void,
    pub GetFloatArrayRegion: *mut c_void,
    pub GetDoubleArrayRegion: *mut c_void,
    pub SetBooleanArrayRegion: *mut c_void,
    pub SetByteArrayRegion: unsafe extern "C" fn(*mut JNIEnv, jbyteArray, jsize, jsize, *const jbyte),
    pub SetCharArrayRegion: *mut c_void,
    pub SetShortArrayRegion: *mut c_void,
    pub SetIntArrayRegion: unsafe extern "C" fn(*mut JNIEnv, jintArray, jsize, jsize, *const jint),
    pub SetLongArrayRegion: *mut c_void,
    pub SetFloatArrayRegion: *mut c_void,
    pub SetDoubleArrayRegion: *mut c_void,
    pub RegisterNatives: *mut c_void,
    pub UnregisterNatives: *mut c_void,
    pub MonitorEnter: *mut c_void,
    pub MonitorExit: *mut c_void,
    pub GetJavaVM: unsafe extern "C" fn(*mut JNIEnv, *mut *mut JavaVM) -> jint,
    pub GetStringRegion: *mut c_void,
    pub GetStringUTFRegion: *mut c_void,
    pub GetPrimitiveArrayCritical: *mut c_void,
    pub ReleasePrimitiveArrayCritical: *mut c_void,
    pub GetStringCritical: *mut c_void,
    pub ReleaseStringCritical: *mut c_void,
    pub NewWeakGlobalRef: *mut c_void,
    pub DeleteWeakGlobalRef: *mut c_void,
    pub ExceptionCheck: unsafe extern "C" fn(*mut JNIEnv) -> jboolean,
}

static JAVA_VM: AtomicPtr<JavaVM> = AtomicPtr::new(std::ptr::null_mut());
static BRIDGE_OBJ: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

static mut MID_TRANSMIT_IR: jmethodID = std::ptr::null_mut();
static mut MID_HAPTIC: jmethodID = std::ptr::null_mut();
static mut MID_MULTICAST: jmethodID = std::ptr::null_mut();
static mut MID_OPEN_INPUT: jmethodID = std::ptr::null_mut();
static mut MID_RASTER_TEXT: jmethodID = std::ptr::null_mut();
static mut MID_REQ_RENDER: jmethodID = std::ptr::null_mut();
static mut MID_TLS_CONNECT: jmethodID = std::ptr::null_mut();
static mut MID_TLS_WRITE: jmethodID = std::ptr::null_mut();
static mut MID_TLS_READ: jmethodID = std::ptr::null_mut();
static mut MID_TLS_TIMEOUT: jmethodID = std::ptr::null_mut();
static mut MID_TLS_CLOSE: jmethodID = std::ptr::null_mut();
static mut MID_ATV_SECRET: jmethodID = std::ptr::null_mut();

type LogPrintFn = unsafe extern "C" fn(c_int, *const c_char, *const c_char, ...) -> c_int;
static mut LOG_FN: Option<LogPrintFn> = None;
static LOG_INIT: Once = Once::new();

#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

pub fn log_info(msg: &str) {
    LOG_INIT.call_once(|| unsafe {
        let h = dlopen(b"liblog.so\0".as_ptr() as *const c_char, 1);
        if !h.is_null() {
            let p = dlsym(h, b"__android_log_print\0".as_ptr() as *const c_char);
            if !p.is_null() {
                LOG_FN = Some(std::mem::transmute(p));
            }
        }
    });
    if let Ok(cstr) = CString::new(msg) {
        unsafe {
            if let Some(f) = LOG_FN {
                f(4, b"C4Remote\0".as_ptr() as *const c_char, b"%s\0".as_ptr() as *const c_char, cstr.as_ptr());
            }
        }
    }
}

pub unsafe fn register_vm(vm: *mut JavaVM) {
    JAVA_VM.store(vm, Ordering::Release);
}

pub unsafe fn register_bridge(env: *mut JNIEnv, activity_obj: jobject) {
    let old = BRIDGE_OBJ.load(Ordering::Acquire);
    if !old.is_null() {
        ((**env).DeleteGlobalRef)(env, old);
    }
    let gref = ((**env).NewGlobalRef)(env, activity_obj);
    BRIDGE_OBJ.store(gref, Ordering::Release);

    let cls = ((**env).GetObjectClass)(env, gref);
    macro_rules! mid {
        ($name:literal, $sig:literal) => {
            ((**env).GetMethodID)(
                env,
                cls,
                concat!($name, "\0").as_ptr() as *const c_char,
                concat!($sig, "\0").as_ptr() as *const c_char,
            )
        };
    }
    MID_TRANSMIT_IR = mid!("jniTransmitIr", "(I[I)V");
    MID_HAPTIC = mid!("jniHaptic", "(I)V");
    MID_MULTICAST = mid!("jniSetMulticast", "(Z)V");
    MID_OPEN_INPUT = mid!("jniOpenDialog", "(I)V");
    MID_RASTER_TEXT = mid!("jniRasterTextSlot", "(ILjava/lang/String;FZ)I");
    MID_REQ_RENDER = mid!("jniRequestRender", "()V");
    MID_TLS_CONNECT = mid!("jniTlsConnect", "(Ljava/lang/String;II)J");
    MID_TLS_WRITE = mid!("jniTlsWrite", "(J[B)Z");
    MID_TLS_READ = mid!("jniTlsRead", "(J[B)I");
    MID_TLS_TIMEOUT = mid!("jniTlsSetTimeout", "(JI)V");
    MID_TLS_CLOSE = mid!("jniTlsClose", "(J)V");
    MID_ATV_SECRET = mid!("jniComputeAtvSecret", "(JLjava/lang/String;)[B");
    ((**env).DeleteLocalRef)(env, cls);
}

pub unsafe fn jstr_to_string(env: *mut JNIEnv, s: jstring) -> String {
    if s.is_null() {
        return String::new();
    }
    let ptr = ((**env).GetStringUTFChars)(env, s, std::ptr::null_mut());
    if ptr.is_null() {
        return String::new();
    }
    let out = CStr::from_ptr(ptr).to_string_lossy().to_string();
    ((**env).ReleaseStringUTFChars)(env, s, ptr);
    out
}

unsafe fn with_env<F, R>(f: F) -> Option<R>
where
    F: FnOnce(*mut JNIEnv, jobject) -> R,
{
    let vm = JAVA_VM.load(Ordering::Acquire);
    let obj = BRIDGE_OBJ.load(Ordering::Acquire);
    if vm.is_null() || obj.is_null() {
        return None;
    }
    let mut env: *mut JNIEnv = std::ptr::null_mut();
    let res = ((**vm).GetEnv)(vm, (&mut env as *mut *mut JNIEnv) as *mut *mut c_void, 0x00010006);
    let mut attached = false;
    if res == -2 {
        if ((**vm).AttachCurrentThread)(vm, &mut env, std::ptr::null_mut()) != 0 {
            return None;
        }
        attached = true;
    } else if res != 0 || env.is_null() {
        return None;
    }
    ((**env).PushLocalFrame)(env, 16);
    let out = f(env, obj);
    if ((**env).ExceptionCheck)(env) != 0 {
        ((**env).ExceptionClear)(env);
    }
    ((**env).PopLocalFrame)(env, std::ptr::null_mut());
    let _ = attached; // Keep daemon thread attached cleanly or let ART detach on exit
    Some(out)
}

pub fn transmit_ir(freq_hz: i32, pulses: &[i32]) {
    unsafe {
        let _ = with_env(|env, obj| {
            if MID_TRANSMIT_IR.is_null() {
                return;
            }
            let arr = ((**env).NewIntArray)(env, pulses.len() as jsize);
            if !arr.is_null() {
                ((**env).SetIntArrayRegion)(env, arr, 0, pulses.len() as jsize, pulses.as_ptr());
                ((**env).CallVoidMethod)(env, obj, MID_TRANSMIT_IR, freq_hz as jint, arr);
            }
        });
    }
}

pub fn haptic(style: i32) {
    unsafe {
        let _ = with_env(|env, obj| {
            if !MID_HAPTIC.is_null() {
                ((**env).CallVoidMethod)(env, obj, MID_HAPTIC, style as jint);
            }
        });
    }
}

pub fn acquire_multicast_lock(enable: bool) {
    unsafe {
        let _ = with_env(|env, obj| {
            if !MID_MULTICAST.is_null() {
                ((**env).CallVoidMethod)(env, obj, MID_MULTICAST, if enable { 1u32 } else { 0u32 });
            }
        });
    }
}

pub fn open_dialog(kind: i32) {
    unsafe {
        let _ = with_env(|env, obj| {
            if !MID_OPEN_INPUT.is_null() {
                ((**env).CallVoidMethod)(env, obj, MID_OPEN_INPUT, kind as jint);
            }
        });
    }
}

pub fn raster_text_slot(slot: i32, text: &str, px_size: f32, bold: bool) -> (i32, i32) {
    let cstr = match CString::new(text) {
        Ok(c) => c,
        Err(_) => return (0, 0),
    };
    unsafe {
        with_env(|env, obj| {
            if MID_RASTER_TEXT.is_null() {
                return (0, 0);
            }
            let jtxt = ((**env).NewStringUTF)(env, cstr.as_ptr());
            let packed = ((**env).CallIntMethod)(
                env,
                obj,
                MID_RASTER_TEXT,
                slot as jint,
                jtxt,
                px_size as f64, // C varargs promotes float -> double!
                if bold { 1u32 } else { 0u32 },
            );
            let w = (packed >> 16) & 0xFFFF;
            let h = packed & 0xFFFF;
            (w, h)
        })
        .unwrap_or((0, 0))
    }
}

pub fn request_render() {
    unsafe {
        let _ = with_env(|env, obj| {
            if !MID_REQ_RENDER.is_null() {
                ((**env).CallVoidMethod)(env, obj, MID_REQ_RENDER);
            }
        });
    }
}

pub fn tls_connect(host: &str, port: i32, timeout_ms: i32) -> i64 {
    let cstr = match CString::new(host) {
        Ok(c) => c,
        Err(_) => return -1,
    };
    unsafe {
        with_env(|env, obj| {
            if MID_TLS_CONNECT.is_null() {
                return -1;
            }
            let jh = ((**env).NewStringUTF)(env, cstr.as_ptr());
            ((**env).CallLongMethod)(env, obj, MID_TLS_CONNECT, jh, port as jint, timeout_ms as jint)
        })
        .unwrap_or(-1)
    }
}

pub fn tls_write(handle: i64, data: &[u8]) -> bool {
    unsafe {
        with_env(|env, obj| {
            if MID_TLS_WRITE.is_null() {
                return false;
            }
            let arr = ((**env).NewByteArray)(env, data.len() as jsize);
            if arr.is_null() {
                return false;
            }
            ((**env).SetByteArrayRegion)(env, arr, 0, data.len() as jsize, data.as_ptr() as *const jbyte);
            ((**env).CallBooleanMethod)(env, obj, MID_TLS_WRITE, handle as jlong, arr) != 0
        })
        .unwrap_or(false)
    }
}

pub fn tls_read(handle: i64, buf: &mut [u8]) -> i32 {
    unsafe {
        with_env(|env, obj| {
            if MID_TLS_READ.is_null() {
                return -1;
            }
            let arr = ((**env).NewByteArray)(env, buf.len() as jsize);
            if arr.is_null() {
                return -1;
            }
            let n = ((**env).CallIntMethod)(env, obj, MID_TLS_READ, handle as jlong, arr);
            if n > 0 && (n as usize) <= buf.len() {
                ((**env).GetByteArrayRegion)(env, arr, 0, n as jsize, buf.as_mut_ptr() as *mut jbyte);
            }
            n
        })
        .unwrap_or(-1)
    }
}

pub fn tls_set_timeout(handle: i64, ms: i32) {
    unsafe {
        let _ = with_env(|env, obj| {
            if !MID_TLS_TIMEOUT.is_null() {
                ((**env).CallVoidMethod)(env, obj, MID_TLS_TIMEOUT, handle as jlong, ms as jint);
            }
        });
    }
}

pub fn tls_close(handle: i64) {
    unsafe {
        let _ = with_env(|env, obj| {
            if !MID_TLS_CLOSE.is_null() {
                ((**env).CallVoidMethod)(env, obj, MID_TLS_CLOSE, handle as jlong);
            }
        });
    }
}

pub fn compute_atv_secret(handle: i64, pin_hex: &str) -> Option<Vec<u8>> {
    let cstr = CString::new(pin_hex).ok()?;
    unsafe {
        with_env(|env, obj| {
            if MID_ATV_SECRET.is_null() {
                return None;
            }
            let jpin = ((**env).NewStringUTF)(env, cstr.as_ptr());
            let arr = ((**env).CallObjectMethod)(env, obj, MID_ATV_SECRET, handle as jlong, jpin) as jbyteArray;
            if arr.is_null() {
                return None;
            }
            let len = ((**env).GetArrayLength)(env, arr) as usize;
            let mut out = vec![0u8; len];
            if len > 0 {
                ((**env).GetByteArrayRegion)(env, arr, 0, len as jsize, out.as_mut_ptr() as *mut jbyte);
            }
            Some(out)
        })
        .flatten()
    }
}
