//! Bidirectional wasmtime demo: Rust host <-> Go (TinyGo) WASM guest.
//!
//! Direction 1 (host -> guest): the host calls the guest's exported `add`.
//! Direction 2 (guest -> host): the guest calls the host's `host_log`
//!   while `add` runs, passing a (ptr, len) pair into its linear memory.

fn main() -> anyhow::Result<()> {
    let engine = wasmtime::Engine::default();

    // Linker: WASI preview1 (the TinyGo module imports fd_write,
    // proc_exit, random_get) plus our own host function.
    // Note: add_to_linker_sync takes a closure extracting &mut WasiP1Ctx
    // from the host state; here the host state IS the WasiP1Ctx.
    let mut linker = wasmtime::Linker::new(&engine);
    wasmtime_wasi::preview1::add_to_linker_sync(&mut linker, |cx| cx)?;

    // env.host_log(ptr: i32, len: i32) — read the guest's string out of
    // its linear memory and print it.
    linker.func_wrap(
        "env",
        "host_log",
        |mut caller: wasmtime::Caller<'_, wasmtime_wasi::preview1::WasiP1Ctx>, ptr: i32, len: i32| -> anyhow::Result<()> {
            let memory = caller
                .get_export("memory")
                .and_then(|e| e.into_memory())
                .ok_or_else(|| anyhow::anyhow!("guest did not export memory"))?;
            let data = memory.data(&caller);
            let s = std::str::from_utf8(&data[ptr as usize..(ptr as usize + len as usize)])?;
            println!("[guest -> host] {s}");
            Ok(())
        },
    )?;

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

    // Entry point: TinyGo 0.44 `-target=wasi` builds a *command* module,
    // so there is no `_initialize` (reactor convention) — it exports
    // `_start`, which runs the runtime init + main() and then exits via
    // proc_exit(0). Calling it is harmless (verified) and future-proof if
    // main() ever gains setup code. Exit code 0 surfaces as I32Exit(0),
    // which is success, not an error.
    if let Some(init) = instance.get_export(&mut store, "_initialize") {
        init.into_func()
            .unwrap()
            .call(&mut store, &[], &mut [])?;
    } else if let Some(start) = instance.get_export(&mut store, "_start") {
        match start.into_func().unwrap().call(&mut store, &[], &mut []) {
            Ok(()) => {}
            Err(e) => match e.downcast_ref::<wasmtime_wasi::I32Exit>() {
                Some(exit) if exit.0 == 0 => {}
                _ => return Err(e),
            },
        }
    }

    // Direction 1: host -> guest.
    let add = instance.get_typed_func::<(i32, i32), i32>(&mut store, "add")?;
    let result = add.call(&mut store, (40, 2))?;
    println!("[host -> guest] add(40, 2) = {result}");

    Ok(())
}
