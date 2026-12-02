use wasmtime::{Caller, Linker};
use wasmtime_wasi::preview1::WasiP1Ctx;

pub(crate) fn add_to_linker(linker: &mut Linker<WasiP1Ctx>) -> anyhow::Result<()> {
    // WASI preview1 provides the imports used by the guest (stdout, etc.).
    wasmtime_wasi::preview1::add_to_linker_sync(linker, |cx| cx)?;

    // env.host_log reads a string from the guest's linear memory.
    // ptr/len come from untrusted guest code: every failure must return Err
    // (the guest traps) rather than panic (which would crash the host).
    linker.func_wrap(
        "env",
        "host_log",
        |mut caller: Caller<'_, WasiP1Ctx>, ptr: u32, len: u32| -> anyhow::Result<()> {
            let memory = caller
                .get_export("memory")
                .and_then(|e| e.into_memory())
                .ok_or_else(|| anyhow::anyhow!("guest did not export memory"))?;
            let data = memory.data(&caller);
            // u32 -> usize is lossless on the 32/64-bit hosts wasmtime supports.
            let start = ptr as usize;
            let end = start
                .checked_add(len as usize)
                .ok_or_else(|| anyhow::anyhow!("host_log: ptr + len overflows"))?;
            let bytes = data.get(start..end).ok_or_else(|| {
                anyhow::anyhow!(
                    "host_log: range {start}..{end} out of bounds (guest memory is {} bytes)",
                    data.len()
                )
            })?;
            let s = std::str::from_utf8(bytes)?;
            println!("[guest -> host] {s}");
            Ok(())
        },
    )?;

    Ok(())
}
