# lor-readback

Windows x64 只读示例，输出 Lorica 0.28.0 部分重构数据。程序使用内置数据，不读取原软件，也不能替换 lor.exe 或 lor-supervisor.exe。

在此目录打开 PowerShell，执行 `.\lor-readback.exe`。预期输出见 [lor-readback.txt](lor-readback.txt)。

## 从源码验证

```powershell
cargo test --offline --locked
cargo build --release --offline --locked --example readback
.\target\release\examples\readback.exe
```

本次使用 Rust 1.100.1 Windows GNU 工具链，24 项测试通过，发布版输出的 74 行与保存结果一致。测试范围仅限重构工程。

随附 EXE 的 SHA-256 为 `94686B143C90C0CAF87482D80915897A42D7A850A2DA6F327D2B725E31A69E80`。
