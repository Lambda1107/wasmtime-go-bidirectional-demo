# wasmtime 双向调用最小示例：Rust 宿主 + Go（TinyGo）WASM

一个最小 demo，演示宿主和 WASM 模块之间的**双向调用**：

1. **宿主 → WASM**：Rust 宿主调用 guest 导出的 `add(40, 2)`，拿到 `42`。
2. **WASM → 宿主**：guest 在 `add` 内部调用宿主提供的 `host_log`，把字符串 `"add called"` 传回宿主打印。

```
Rust host (wasmtime)                  Go guest (TinyGo, demo.wasm)
┌──────────────────────┐              ┌──────────────────────┐
│  linker.func_wrap    │  host_log    │  //go:wasmimport    │
│  "env.host_log"  ◄───┼──────────────│  env host_log        │
│                      │  (ptr, len)  │    ▲                 │
│  instance.add(40, 2) │              │    │ log("add called")│
│  ────────────────────┼────────────► │  //export add       │
│  println! result     │   returns 42 │  return a + b        │
└──────────────────────┘              └──────────────────────┘
```

## 为什么 guest 必须用 TinyGo

标准 Go（`GOOS=wasip1`）只能编出 **WASI 命令模块**（带 `main` + `_start`，跑一次就退出），**不能导出函数给宿主调用**。TinyGo 支持 `//export`，能把 Go 函数导出成 WASM 导出项，宿主才能像调普通函数一样调它。

实测（TinyGo 0.44.0 + Go 1.25.3）：

- `//export add`：导出成功，宿主可直接调用。
- `//go:wasmimport env host_log`：可用，guest 可以 import 宿主函数。
- 注意：`-target=wasi` 编出来的是**命令模块**，它导出的是 `_start` 而不是 reactor 的 `_initialize`。宿主会先调 `_start`（跑运行时初始化 + 空的 `main()`，随后以退出码 0 退出），再调 `add`。实测不调 `_start` 直接调 `add` 也能工作，但先调 `_start` 更符合 WASI 命令模块的约定。

## 前置要求

- Rust / cargo（stable）
- Go 1.25.x
- TinyGo 0.44.0（本机装在 `~/workspace/tools/tinygo`，用的是 `~/workspace/tools/go/bin/go`）
- Binaryen（提供 `wasm-opt`，macOS 可用 `brew install binaryen`）

## 构建与运行

```bash
./build.sh    # TinyGo 编 guest -> guest/demo.wasm，再 cargo build 宿主
cargo run     # 运行
```

期望输出：

```
[guest -> host] add called
[host -> guest] add(40, 2) = 42
```

第一行是方向 2（guest 调宿主），第二行是方向 1（宿主调 guest）。顺序上 `[guest -> host]` 先出现，因为 `add` 内部先调 `host_log` 再返回结果。

## 文件说明

| 文件 | 说明 |
|---|---|
| `guest/main.go` | Go guest：`//export add` + `//go:wasmimport env host_log` |
| `guest/go.mod` | guest 的 Go module |
| `src/main.rs` | Rust 宿主入口：创建引擎和实例，调用 guest 的 `add` |
| `src/host.rs` | 注册 WASI 和 `env.host_log` 宿主函数 |
| `src/guest.rs` | 初始化 guest，处理 `_initialize`、`_start` 和正常退出 |
| `Cargo.toml` | 宿主依赖：wasmtime 30、wasmtime-wasi 30、anyhow 1 |
| `build.sh` | 一键构建（guest + host） |
| `guest/demo.wasm` | 构建产物（不提交，`.gitignore` 已排除） |

## 关键细节

- **字符串怎么过边界**：WASM 和宿主之间没有"传字符串"这个原生操作。guest 把字符串的字节放在自己的线性内存里，调 `host_log(ptr, len)` 只传指针和长度；宿主从 guest 导出的 `memory` 里把那段字节读出来再解码。
- **退出码 0 也是个"错误"**：WASI 命令模块的 `_start` 跑完 `main` 后调 `proc_exit(0)`，wasmtime 会把它以 `I32Exit(0)` 错误的形式返回。宿主里要单独判断：退出码 0 当成功处理。
- **内存小机器构建**：wasmtime + Cranelift 编译很吃内存，`build.sh` 默认 `CARGO_BUILD_JOBS=2`；如果 OOM，用 `CARGO_BUILD_JOBS=1 ./build.sh`。
