# Remote Control 夜间开发进度存档 (`PROGRESS.md`)

- **工作目录**：`d:\NAS\remote-control`（独立于 `d:\NAS\desktop` 的 `MyRemote`，未改动原有项目）
- **本地环境**：Rust `1.100.0` / Cargo `1.100.0`（Windows x86_64）
- **当前状态**：已完成原版编译、核心单测与 CLI 实测验证，达到首个稳定里程碑。

---

## 一、已完成事项与验证结果

1. **源码拉取与索引修复**：
   - 从 `https://github.com/Peteroooooooo/remote-control` 克隆完整源码至 `d:\NAS\remote-control`。
   - 新增 [`.cargo/config.toml`](.cargo/config.toml) 修复全局 `rsproxy-sparse` 缺少末尾 `/` 导致的 Cargo 索引更新报错。
2. **Release 编译通过**：
   - 执行 `cargo build --release -p remote-control` 成功（Fat LTO 优化）。
   - 产物路径：`D:\NAS\remote-control\target\release\remote-control.exe`（`24,062,976` 字节，约 `22.95 MB`）。
3. **单元测试通过**：
   - `cargo test -p rc-ident -p rc-proto -p rc-stream` 全部通过（`rc-proto` 57 passed、`rc-stream` 49 passed，0 failed）。
4. **命令行功能自检通过**：
   - `remote-control.exe --help`、`id`、`devices`、`service-status`、`enc-test`、`host --help`、`view --help`、`set --help`、`doctor --help` 均正常返回退出码 `0`。
   - 本机设备 ID：`1622c1819ac0be6d32d37be934d7e4e44dcd5cf8585fdffc2c6653ee67bb088c`，配置与日志目录：`C:\Users\Administrator\AppData\Roaming\remote-control`。

---

## 二、如何启动主控端和被控端

所有功能均集成在单文件 `D:\NAS\remote-control\target\release\remote-control.exe` 中：

1. **图形界面大厅模式（主控 + 被控一体，最常用）**：
   - 直接双击 `remote-control.exe` 或命令行运行 `remote-control.exe lobby`（不带参数默认就是 `lobby`）。
   - 局域网设备会在「临时设备」自动发现；跨网络可复制连接码或加为信任设备 /「我的设备」。
2. **纯被控端启动（无大厅窗口）**：
   - 前台无窗口在线：`remote-control.exe host`（可加 `--allow <主控设备ID>` 免弹窗直连，或 `--no-lan` 关闭局域网广播）。
   - **开机自启后台服务（推荐，支持锁屏 / 登录界面 / UAC 控制）**：以管理员权限执行 `remote-control.exe install-service`，可用 `remote-control.exe service-status` 查看状态，或 `uninstall-service` 卸载。
3. **纯主控端直连指定设备**：
   - 命令行直接拉起远程桌面窗口：`remote-control.exe view <目标设备ID>`（同机测试防键鼠回环可加 `--view-only`；可加 `--addr <IP:Port>` 或 `--via <RelayUrl>`）。
   - 其他实用 CLI：`remote-control.exe id`（查看本机 ID）、`devices`（列出设备）、`shell <设备>`、`exec <设备> "<命令>"`、`cp <源> <目标>`、`doctor`（网络与中转诊断）。

---

## 三、中转服务器在哪里配置

1. **免改代码直接配置（运行时配置，推荐先测）**：
   - **配置文件路径**：`%APPDATA%\remote-control\settings.txt`（即 `C:\Users\Administrator\AppData\Roaming\remote-control\settings.txt`）。
   - **命令行一键配置**：
     ```powershell
     remote-control.exe set relay <rcr1中转码> public off
     ```
     （设为只被控可追加 `host-only on`；也可在图形界面 **「设置 → 自建中转 / 公网辅助连接」** 中修改）。
2. **源码硬编码默认配置（定制版打包前修改）**：
   - **客户端默认设置**：[`apps/remote-control/src/store.rs`](apps/remote-control/src/store.rs#L278-L294) 中的 `Settings::default()`（修改 `relays` 预填自建服务器/DDNS，将 `public_relays` 设为 `false` 彻底关闭 iroh 公共辅助节点，按需将 `primary` 设为 `true`）。
   - **默认公共 iroh 节点列表**：[`crates/rc-proto/src/net.rs`](crates/rc-proto/src/net.rs#L20-L25) 中的 `PUBLIC_RELAYS` 常量数组（4 个 `*.relay.n0.iroh.link.` 节点）。
3. **私有中转服务端部署**：
   - 服务端位于 [`apps/rc-relay`](apps/rc-relay)，支持 Docker 或 Rust 编译部署在你的云服务器/server 上，放行 `7842/UDP`（快速通道）与 `7843/TCP`（回退通道），启动后从日志或 `rc-relay ui` 复制 `rcr1…` 中转码填入各端即可。

---

## 四、后续定制计划（待用户确认）

- 若需将你的云服务器 IP / DDNS 域名（如 `lyu5201314.duckdns.org`）直接写死进默认配置并关闭 `public_relays`，修改 `store.rs` 与 `net.rs` 后重新编译 Release 即可。
- 如需针对 `rc-relay` 进行 Linux musl 交叉编译并部署到 server / 云服务器，可进一步执行编译与部署验证。
