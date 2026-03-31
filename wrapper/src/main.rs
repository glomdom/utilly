use std::{env, fs, process::Command};

fn main() {
    let args = env::args().collect::<Vec<_>>();

    if args.len() < 2 {
        eprintln!("usage: wrapper <WRAPPER> <REAL> [...options]");
    }

    let real = &args[1];
    let original_java_args = &args[2..];

    let mut clean_args = Vec::new();
    for arg in original_java_args {
        if arg == "-XX:+DisableAttachMechanism" {
            println!("[!] Intercepted and removed DisableAttachMechanism argument!");

            continue;
        }

        clean_args.push(arg);
    }

    let renamed = real.replace("javaw.exe", "javaw_.exe");
    let _ = fs::copy(real, &renamed);

    let mut child = Command::new(&renamed);

    child.args(&clean_args);

    child.env_remove("_JAVA_OPTIONS");
    child.env_remove("JAVA_TOOL_OPTIONS");
    child.env_remove("JDK_JAVA_OPTIONS");

    println!("[+] Spawning bypass JVM...");

    let mut process = child.spawn().expect("Failed to start JVM");

    println!("[+] OK! Waiting for exit...");

    let status = process.wait().expect("Failed to wait on JVM");
    let _ = fs::remove_file(&renamed);

    std::process::exit(status.code().unwrap_or(1))
}
