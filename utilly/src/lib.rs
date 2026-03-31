use std::fs::OpenOptions;
use std::io::Write;
use std::{ffi::c_char, os::raw::c_void};

use jni::{JavaVM, sys::jint};

#[link(name = "kernel32")]
unsafe extern "system" {
    unsafe fn AllocConsole() -> i32;
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "system" fn Agent_OnAttach(
    vm_ptr: *mut jni::sys::JavaVM,
    _options: *mut c_char,
    _reserved: *mut c_void,
) -> jint {
    unsafe {
        AllocConsole();
    }

    let mut console = OpenOptions::new()
        .write(true)
        .open("CONOUT$")
        .expect("Failed to open CONOUT$");

    writeln!(console, "[+] spawned a lil console").unwrap();

    unsafe {
        let vm = JavaVM::from_raw(vm_ptr);
        let attach_result = vm.attach_current_thread(|mut _env| {
            writeln!(console, "[+] injected to jvm thread").unwrap();

            Ok::<(), jni::errors::Error>(())
        });

        if attach_result.is_err() {
            writeln!(console, "[-] failed to inject in jvm thread").unwrap();
        }
    }

    jni::sys::JNI_OK
}
