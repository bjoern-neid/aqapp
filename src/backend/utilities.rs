/// Returns whether the app was compiled for the WASM target.
pub fn is_app_compiled_for_wasm() -> bool {
    cfg!(target_family = "wasm")
}
