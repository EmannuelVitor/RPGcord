//! Os nomes `Java_app_cantinho_Core_*`: só lêem os argumentos e chamam as funções de `lib.rs`.

use jni::{
    objects::{GlobalRef, JByteArray, JClass, JObject, JString},
    sys::{jboolean, jbyteArray, jint, jstring},
    JNIEnv, JavaVM,
};

use crate::{
    accept, add_image, backup, catalog, close, create_campaign, delete, disconnect, execute,
    forget_port, image, join, leave, open, open_network, reconnect, reject, restore, save_note,
    set_name, state, template_file,
};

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
    listener: JObject,
) -> jstring {
    let dir = read(&mut env, &dir);
    // a referência global vive no aviso e é solta quando a mesa fecha e a rede termina
    let (Ok(vm), Ok(listener)) = (env.get_java_vm(), env.new_global_ref(listener)) else {
        return write(&env, r#"{"err":"invalid"}"#.into());
    };
    write(&env, open(&dir, move || changed(&vm, &listener)))
}

/// Avisa o Kotlin, de qualquer thread. Uma falha na tela não volta para o núcleo.
fn changed(vm: &JavaVM, listener: &GlobalRef) {
    if let Ok(mut env) = vm.attach_current_thread() {
        if env.call_method(listener, "changed", "()V", &[]).is_err() {
            let _ = env.exception_clear();
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_close(_: JNIEnv, _: JClass) {
    close();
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

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_execute(
    mut env: JNIEnv,
    _: JClass,
    campaign: JString,
    command: JString,
) -> jstring {
    let campaign = read(&mut env, &campaign);
    let command = read(&mut env, &command);
    write(&env, execute(&campaign, &command))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_saveNote(
    mut env: JNIEnv,
    _: JClass,
    campaign: JString,
    note: JString,
) -> jstring {
    let campaign = read(&mut env, &campaign);
    let note = read(&mut env, &note);
    write(&env, save_note(&campaign, &note))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_image(
    mut env: JNIEnv,
    _: JClass,
    hash: JString,
) -> jbyteArray {
    let hash = read(&mut env, &hash);
    env.byte_array_from_slice(&image(&hash))
        .map_or(std::ptr::null_mut(), |bytes| bytes.into_raw())
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_disconnect(env: JNIEnv, _: JClass) -> jstring {
    write(&env, disconnect())
}

/// Vazio se não der para ler: o núcleo recusa como qualquer arquivo errado.
fn bytes(env: &JNIEnv, data: &JByteArray) -> Vec<u8> {
    env.convert_byte_array(data).unwrap_or_default()
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_restore(
    env: JNIEnv,
    _: JClass,
    copy: JByteArray,
    replace: jboolean,
) -> jstring {
    let copy = bytes(&env, &copy);
    write(&env, restore(&copy, replace != 0))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_addImage(
    env: JNIEnv,
    _: JClass,
    webp: JByteArray,
    width: jint,
    height: jint,
) -> jstring {
    let webp = bytes(&env, &webp);
    write(&env, add_image(&webp, width, height))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_account(
    mut env: JNIEnv,
    _: JClass,
    action: JString,
    arg: JString,
) -> jstring {
    let action = read(&mut env, &action);
    let arg = read(&mut env, &arg);
    write(&env, crate::account(&action, &arg))
}

#[no_mangle]
pub extern "system" fn Java_app_cantinho_Core_cloud(
    mut env: JNIEnv,
    _: JClass,
    action: JString,
    campaign: JString,
    arg: JString,
) -> jstring {
    let action = read(&mut env, &action);
    let campaign = read(&mut env, &campaign);
    let arg = read(&mut env, &arg);
    write(&env, crate::cloud(&action, &campaign, &arg))
}

/// As chamadas que recebem um texto só.
macro_rules! one_text {
    ($($java:ident => $act:path),* $(,)?) => {$(
        #[no_mangle]
        pub extern "system" fn $java(mut env: JNIEnv, _: JClass, text: JString) -> jstring {
            let text = read(&mut env, &text);
            write(&env, $act(&text))
        }
    )*};
}

one_text! {
    Java_app_cantinho_Core_setName => set_name,
    Java_app_cantinho_Core_openNetwork => open_network,
    Java_app_cantinho_Core_forgetPort => forget_port,
    Java_app_cantinho_Core_join => join,
    Java_app_cantinho_Core_reconnect => reconnect,
    Java_app_cantinho_Core_accept => accept,
    Java_app_cantinho_Core_reject => reject,
    Java_app_cantinho_Core_leave => leave,
    Java_app_cantinho_Core_delete => delete,
    Java_app_cantinho_Core_backup => backup,
    Java_app_cantinho_Core_templateFile => template_file,
}
