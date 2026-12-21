use jni::{
    objects::{JClass, JString},
    sys::jstring,
    JNIEnv,
};
use std::path::Path;

#[no_mangle]
pub extern "system" fn Java_org_latilume_app_Pairing_execute(
    mut env: JNIEnv,
    _class: JClass,
    directory: JString,
    action: JString,
    argument: JString,
) -> jstring {
    let mut invoke = || -> Option<String> {
        let path: String = env.get_string(&directory).ok()?.into();
        let action: String = env.get_string(&action).ok()?.into();
        let arg: String = env.get_string(&argument).ok()?.into();
        let value = super::execute(Path::new(&path), &action, &arg).ok()?;
        Some(value.to_string())
    };
    let json = invoke().unwrap_or_else(|| "{}".into());
    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_org_latilume_app_Planner_estimate(
    mut env: JNIEnv,
    _class: JClass,
    request: JString,
    disk: jni::sys::jlong,
    memory: jni::sys::jlong,
) -> jstring {
    let mut invoke = || -> Option<String> {
        let raw: String = env.get_string(&request).ok()?.into();
        let abi = match std::env::consts::ARCH {
            "arm" => "armeabi-v7a",
            "aarch64" => "arm64-v8a",
            other => other,
        };
        super::planner::estimate(
            serde_json::from_str(&raw).ok()?,
            abi,
            disk.try_into().ok(),
            memory.try_into().ok(),
        )
        .map(|v| v.to_string())
    };
    let json = invoke().unwrap_or_else(|| "{}".into());
    env.new_string(json)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}
