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
