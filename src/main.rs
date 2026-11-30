//! Bidirectional wasmtime demo: Rust host <-> Go (TinyGo) WASM guest.
//!
//! Direction 1 (host -> guest): the host calls the guest's exported `add`.
//! Direction 2 (guest -> host): the guest calls the host's `host_log`
//!   while `add` runs, passing a (ptr, len) pair into its linear memory.

mod guest;
mod host;

fn main() -> anyhow::Result<()> {
    let engine = wasmtime::Engine::default();

    let mut linker = wasmtime::Linker::new(&engine);
    host::add_to_linker(&mut linker)?;

    // Note: args() returns &mut Self (not a Result); build() returns the
    // preview2 WasiCtx — build_p1() is the one returning WasiP1Ctx.
    let wasi: wasmtime_wasi::preview1::WasiP1Ctx = wasmtime_wasi::WasiCtxBuilder::new()
        .args(&["demo.wasm"])
        .inherit_stdout()
        .inherit_stderr()
        .build_p1();
    let mut store = wasmtime::Store::new(&engine, wasi);

    let wasm_path = concat!(env!("CARGO_MANIFEST_DIR"), "/guest/demo.wasm");
    let module = wasmtime::Module::from_file(&engine, wasm_path)?;
    let instance = linker.instantiate(&mut store, &module)?;

    guest::initialize(&instance, &mut store)?;

    // Direction 1: host -> guest.
    let add = instance.get_typed_func::<(i32, i32), i32>(&mut store, "add")?;
    let result = add.call(&mut store, (40, 2))?;
    println!("[host -> guest] add(40, 2) = {result}");

    Ok(())
}
