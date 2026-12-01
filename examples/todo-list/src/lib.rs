use std::sync::atomic::{AtomicU32, Ordering};

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

#[unsafe(no_mangle)]
pub extern "C" fn fastui_next_id() -> u32 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}
