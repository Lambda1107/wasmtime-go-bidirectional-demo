use wasmtime::{Instance, Store};
use wasmtime_wasi::preview1::WasiP1Ctx;

pub(crate) fn initialize(instance: &Instance, store: &mut Store<WasiP1Ctx>) -> anyhow::Result<()> {
    // A reactor exports _initialize; TinyGo's WASI command exports _start.
    // Treat proc_exit(0) from _start as successful initialization.
    if let Some(init) = instance.get_export(&mut *store, "_initialize") {
        init.into_func().unwrap().call(&mut *store, &[], &mut [])?;
    } else if let Some(start) = instance.get_export(&mut *store, "_start") {
        match start.into_func().unwrap().call(&mut *store, &[], &mut []) {
            Ok(()) => {}
            Err(e) => match e.downcast_ref::<wasmtime_wasi::I32Exit>() {
                Some(exit) if exit.0 == 0 => {}
                _ => return Err(e),
            },
        }
    }
    Ok(())
}
