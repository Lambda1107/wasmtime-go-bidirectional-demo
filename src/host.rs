use wasmtime::{Caller, Linker};
use wasmtime_wasi::preview1::WasiP1Ctx;

pub(crate) fn add_to_linker(linker: &mut Linker<WasiP1Ctx>) -> anyhow::Result<()> {
    // WASI preview1 provides the imports used by the TinyGo module.
    wasmtime_wasi::preview1::add_to_linker_sync(linker, |cx| cx)?;

    // env.host_log reads a string from the guest's linear memory.
    linker.func_wrap(
        "env",
        "host_log",
        |mut caller: Caller<'_, WasiP1Ctx>, ptr: i32, len: i32| -> anyhow::Result<()> {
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

    Ok(())
}
