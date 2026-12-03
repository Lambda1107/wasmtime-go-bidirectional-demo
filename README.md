# wasmtime 双向调用最小示例：Rust 宿主 + Rust WASM guest

一个最小 demo，演示宿主和 WASM 模块之间的**双向调用**：

1. **宿主 → WASM**：Rust 宿主调用 guest 导出的 `add(40, 2)`，拿到 `42`。
2. **WASM → 宿主**：guest 在 `add` 内部调用宿主提供的 `host_log`，把字符串 `"add called"` 传回宿主打印。

```
Rust host (wasmtime)                    Rust guest (wasm32-wasip1)
┌──────────────────────┐                ┌──────────────────────┐
│  linker.func_wrap    │   host_log     │  extern "C"          │
│  "env.host_log"  ◄───┼────────────────│  env host_log        │
│                      │   (ptr, len)   │    ▲                 │
│  instance.add(40, 2) │                │    │ log("add called")│
│  ────────────────────┼──────────────► │  #[no_mangle] add    │
│  println! result     │  returns 42    │  return a + b        │
└──────────────────────┘                └──────────────────────┘
```

## 一个 crate，两个目标

host 和 guest 共用同一个 Cargo package，靠目标区分：

| target | 编译目标 | 作用 |
|---|---|---|
| `src/lib.rs`（lib，`crate-type = ["cdylib"]`） | `wasm32-wasip1` | guest：导出 `add` 和 `_initialize`，导入 `env.host_log` |
| `src/main.rs`（bin） | 宿主平台 | host：wasmtime 加载 guest wasm，调用 `add` |

- guest 代码整体 `#[cfg(target_family = "wasm")]`；宿主构建时 lib 编成空 cdylib，不引用 wasm 导入。
- 宿主依赖放在 `[target.'cfg(not(target_family = "wasm"))'.dependencies]`，wasm 构建不会编译 wasmtime。
- guest 用独立的 `[profile.guest]`（`panic = "abort"`、LTO、`opt-level = "s"`），不影响宿主构建。

guest 编出来的是 **WASI reactor**：

- 导出 `add` 给宿主调用；
- 导出 `_initialize`，宿主实例化后先调一次，之后才调 `add`；
- 用 WASI preview1 的 `fd_write` 实现 `println!`（宿主 `inherit_stdout()`）；
- 用 `#[link(wasm_import_module = "env")] extern "C"` 声明宿主函数 `host_log`。

项目不再包含任何 Go/TinyGo 代码或工具链，也不使用 shell 构建脚本。

## 前置要求

- Rust / cargo（stable）
- Rust 标准库的 `wasm32-wasip1` 目标：

  ```bash
  rustup target add wasm32-wasip1
  ```

## 构建与运行

Cargo 每次调用只能编一个 target，所以是两条命令：

```bash
cargo guest    # .cargo/config.toml 里的 alias：
               # cargo build --lib --profile guest --target wasm32-wasip1
cargo run      # 编宿主并运行
```

`cargo build` 本身只编宿主（以及宿主角色的空 lib），不会编 wasm guest。guest 的产物在：

```
target/wasm32-wasip1/guest/bidemo.wasm
```

宿主默认从这个路径加载；也可以用 `BIDEMO_WASM` 指定别的文件：

```bash
BIDEMO_WASM=/path/to/demo.wasm cargo run
```

期望输出：

```
[guest -> host] add called
[guest stdout] add called
[host -> guest] add(40, 2) = 42
```

前两行都发生在 `add` 内部：先调 `host_log`（方向 2），再 `println!` 写 stdout。第三行是 `add` 返回后宿主打印的结果（方向 1）。

## 文件说明

| 文件 | 说明 |
|---|---|
| `src/lib.rs` | Rust guest：导出 `add`，导入 `env.host_log`，用 `println!` 写 stdout |
| `src/main.rs` | Rust 宿主入口：创建引擎和实例，调用 guest 的 `add` |
| `src/host.rs` | 注册 WASI 和 `env.host_log` 宿主函数 |
| `src/init.rs` | 调用 reactor 的 `_initialize` 完成 guest 初始化 |
| `Cargo.toml` | 同一个 package 的 lib/bin 配置、target-gated 依赖、guest profile |
| `.cargo/config.toml` | `cargo guest` alias |
| `target/wasm32-wasip1/guest/bidemo.wasm` | guest 构建产物（不提交，`.gitignore` 已排除） |

## 关键细节

- **字符串怎么过边界**：WASM 和宿主之间没有"传字符串"这个原生操作。guest 把字符串的字节放在自己的线性内存里，调 `host_log(ptr, len)` 只传指针和长度；宿主从 guest 导出的 `memory` 里把那段字节读出来再解码。
- **reactor vs command**：`wasm32-wasip1` + `cdylib` 产出 reactor，入口是 `_initialize` 而不是 `_start`。宿主只需要在实例化后调一次 `_initialize`，不会遇到 command 模块 `proc_exit(0)` 那个"退出码 0 也是错误"的问题。
- **guest 传入的指针不可信**：`host_log` 对 `ptr + len` 做溢出和越界检查，任何失败都返回 `Err`（guest 触发 trap），而不是 panic 掉宿主进程。
- **内存小机器构建**：wasmtime + Cranelift 编译很吃内存，可以用 `CARGO_BUILD_JOBS=2 cargo build`；如果 OOM，用 `CARGO_BUILD_JOBS=1 cargo build`。
