//! WASM guest for the bidirectional demo.
//!
//! Compiled for `wasm32-wasip1` as a WASI reactor: the host runs the exported
//! `_initialize` once, then calls `add`. The host build compiles this lib
//! target for a non-wasm target, where every item below is cfg'd out.

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// Host function: reads `len` bytes at `ptr` from this module's linear
    /// memory and prints them. The host validates the range.
    fn host_log(ptr: *const u8, len: u32);
}

#[cfg(target_family = "wasm")]
fn log(msg: &str) {
    if msg.is_empty() {
        return;
    }
    // Static strings only, so the length always fits in u32.
    unsafe { host_log(msg.as_ptr(), msg.len() as u32) }
}

/// Direction 1 (host -> guest): the host calls `add(40, 2)`.
#[cfg(target_family = "wasm")]
#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    // Direction 2 (guest -> host), followed by a WASI stdout write.
    log("add called");
    println!("[guest stdout] add called");
    a + b
}
