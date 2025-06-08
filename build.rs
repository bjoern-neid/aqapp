use std::env;

fn main() {
    // Path to .lib files from Npcap SDK. Needed in order to build pnet on Windows.
    if let Ok(path) = env::var("NPCAP_LIB_PATH") {
        println!("cargo:rustc-link-search=native={}", path)
    }
}
