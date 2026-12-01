#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn fastui_mark_ready();
}

#[unsafe(no_mangle)]
pub extern "C" fn fastui_start() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        fastui_mark_ready()
    }
}
