//! Os nomes `Java_app_cantinho_Core_*`: só lêem os argumentos e chamam as funções de `lib.rs`.

use jni::{
    objects::{JClass, JString},
    sys::jstring,
    JNIEnv,
};

use crate::{catalog, create_campaign, open, set_name, state};

fn read(env: &mut JNIEnv, text: &JString) -> String {
    env.get_string(text).map(String::from).unwrap_or_default()
}

fn write(env: &JNIEnv, reply: String) -> jstring {
    env.new_string(reply)
        .map_or(std::ptr::null_mut(), |text| text.into_raw())
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_open(
    mut env: JNIEnv,
    _: JClass,
    dir: JString,
) -> jstring {
    let dir = read(&mut env, &dir);
    write(&env, open(&dir))
}

/// `selected` pode ser nulo: só a lista de campanhas.
#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_state(
    mut env: JNIEnv,
    _: JClass,
    selected: JString,
) -> jstring {
    let selected = (!selected.is_null()).then(|| read(&mut env, &selected));
    write(&env, state(selected.as_deref()))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_catalog(env: JNIEnv, _: JClass) -> jstring {
    write(&env, catalog())
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_setName(
    mut env: JNIEnv,
    _: JClass,
    name: JString,
) -> jstring {
    let name = read(&mut env, &name);
    write(&env, set_name(&name))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_createCampaign(
    mut env: JNIEnv,
    _: JClass,
    name: JString,
    description: JString,
) -> jstring {
    let name = read(&mut env, &name);
    let description = read(&mut env, &description);
    write(&env, create_campaign(&name, &description))
}
