//! Host-side initialization of the guest instance.

use wasmtime::{Instance, Store};
use wasmtime_wasi::preview1::WasiP1Ctx;

/// Runs the reactor's `_initialize` export before any guest function is called.
pub(crate) fn initialize(instance: &Instance, store: &mut Store<WasiP1Ctx>) -> anyhow::Result<()> {
    let init = instance
        .get_export(&mut *store, "_initialize")
        .ok_or_else(|| anyhow::anyhow!("guest does not export `_initialize`"))?
        .into_func()
        .ok_or_else(|| anyhow::anyhow!("guest export `_initialize` is not a function"))?;
    init.call(&mut *store, &[], &mut [])?;
    Ok(())
}
