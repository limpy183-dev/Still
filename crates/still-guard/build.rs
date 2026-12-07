// Attaches the icon, version info and manifest to Still.Guard.exe (code signing requires them).
use sha2::{Digest, Sha256};

fn main() {
    println!("cargo:rerun-if-changed=guard.rc");
    println!("cargo:rerun-if-changed=guard.manifest");
    embed_resource::compile("guard.rc", embed_resource::NONE).manifest_required().unwrap();
    // `--install` takes policy.ps1 from the app's folder, which the user's account can change, so it only accepts the
    // script this guard was built with (cli::verified_policy).
    println!("cargo:rerun-if-changed=../../native/policy.ps1");
    let script = std::fs::read("../../native/policy.ps1").expect("native/policy.ps1");
    println!("cargo:rustc-env=STILL_POLICY_SHA256={}", Sha256::digest(&script).iter().map(|b| format!("{b:02x}")).collect::<String>());
    // `--install` runs with administrator rights from that same folder: load Windows DLLs from System32 only, never a
    // DLL placed next to the exe (LOAD_LIBRARY_SEARCH_SYSTEM32 for the exe's own imports).
    println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
}
