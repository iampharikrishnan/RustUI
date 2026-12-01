use std::sync::atomic::{AtomicI32, Ordering};

static COUNT: AtomicI32 = AtomicI32::new(0);

#[unsafe(no_mangle)]
pub extern "C" fn fastui_increment() -> i32 {
    COUNT.fetch_add(1, Ordering::Relaxed) + 1
}

#[unsafe(no_mangle)]
pub extern "C" fn fastui_decrement() -> i32 {
    COUNT.fetch_sub(1, Ordering::Relaxed) - 1
}

#[unsafe(no_mangle)]
pub extern "C" fn fastui_count() -> i32 {
    COUNT.load(Ordering::Relaxed)
}
