# Desync 项目架构与运维交接文档（README.md）

> **致后续接手的 AI Agent / 开发者**：在开始任何开发、排障或发布前，**请先完整阅读本文件**。本项目基于 `Peteroooooooo/remote-control`（Rust + iroh + Windows 原生 DXGI/WGC/GDI）深度定制，独立存放在 `D:\NAS\remote-control`（未改动 `D:\NAS\desktop` 下的 `MyRemote`）。

---

## 1. 项目架构与三节点网络拓扑

**Desync** 采用「P2P 直连优先 + 三节点私有/公共中转容灾 + 级联热更新」架构：

```text
                       ┌──────────────────────────────────┐
                       │   1. 飞牛 NAS（主力私有中转）      │
                       │   lyu5201314.duckdns.org:7843    │
                       │   7842/UDP + 7843/TCP&UDP        │
                       └──────────────────────────────────┘
                                        ▲
  ┌──────────────┐   P2P 直连优先        │ 自动 PING 打分切换   ┌──────────────┐
  │  主控端 PC    │◄────────────────────┼───────────────────►│  被控端 PC    │
  │  Desync.exe  │                      │                    │  Desync.exe  │
  └──────────────┘                      ▼                    └──────────────┘
                       ┌──────────────────────────────────┐
                       │   2. 香港云服务器（备用私有中转）  │
                       │   178.219.5.32:7843              │
                       │   (HTTP 更新域名 lyu6666.duckdns.org)│
                       └──────────────────────────────────┘
                                        │
                                        ▼
                       ┌──────────────────────────────────┐
                       │   3. iroh 官方公共节点（最终兜底）│
                       │   public_relays = true           │
                       └──────────────────────────────────┘
```

### 核心定制特性
1. **三节点 Relay 自动打分**（`apps/remote-control/src/store.rs`、`apps/remote-control/src/node.rs`）：
   - 内置 `DEFAULT_RELAY_CODES`（索引 `0` 为飞牛主力，索引 `1` 为香港备用），`public_relays: true`、`primary: false`，由底层 `iroh` 自动 PING 所有可用节点并按延迟与丢包实时择优。
   - 新电脑首次启动且本地中转列表不足时，后台自动认领并保存飞牛 + 香港两枚中转码。
2. **级联热更新 + `update.bat` 自替换**（`apps/remote-control/src/update.rs`）：
   - 更新检查顺序：
     1. `http://lyu5201314.duckdns.org:8080/latest.json`（飞牛，**1.5 秒超时快速回退**）
     2. `http://lyu6666.duckdns.org:8080/latest.json`（香港 DDNS，6 秒超时）
     3. `http://178.219.5.32:8080/latest.json`（香港直连 IP，绕过 DNS/Fake-IP 兜底）
   - 启用 `.no_proxy()` 防止本地系统代理干扰；下载 `Desync_new.exe` 并校验 SHA-256 后，通过隐藏窗口执行 `update.bat` 完成「等待旧进程退出 → 删旧 → 重命名 → 重启新版本 → 自删除脚本」。
3. **路由器定时重启抗断流加固**（`apps/remote-control/src/view.rs`）：
   - 飞牛 `rc-relay` 配置使用 DDNS 域名 `https://lyu5201314.duckdns.org:7843`（不写死动态 IP）；
   - 主控端断线重连窗口 `REJOIN_FOR` 为 **180 秒**，指数退避 `0.5s → 1s → 2s → 4s → 8s`，每次重连自动调用 `route.refresh_from_node()` 刷新节点地址与 DNS，足以覆盖 OpenWrt 重启、PPPoE 重拨和 DuckDNS 刷新过程。
4. **Windows 7 兼容支持**（`apps/remote-control/build.rs`、`inject.rs`、`capture.rs`）：
   - 链接 `vendor/yy-thunks/objs/x64/YY_Thunks_for_Win7.obj` 填平 Win8/10+ 系统 API；
   - `inject.rs` 触控笔注入 API 改为 `GetProcAddress` 动态加载；
   - `capture.rs` 新增 GDI `BitBlt` 兜底采集（当 DXGI `DuplicateOutput` 不可用时自动切换）。
5. **3D/CAD（UG/NX）中键+左键组合拖拽缩放 & 免确认直连**（`apps/remote-control/src/window.rs`、`node.rs`）：
   - `HELD_BUTTONS` 保留多键按压状态，中键按住拖拽时持续发送纯相对位移 `Msg::MouseDelta`（被控端 `SendInput` 仅传 `MOUSEEVENTF_MOVE`，不带 `MOUSEEVENTF_ABSOLUTE`）；
   - 已在信任列表（`devices.txt`）中的设备跳过弹窗静默直连，陌生/临时连接码设备保留确认弹窗。
6. **Android 客户端定制**（`apps/rc-android`、`crates/rc-android`）：
   - 应用名与归档包名改为 `Desync`（`strings.xml`、`app/build.gradle.kts`），`network_security_config.xml` 放行飞牛/香港明文 HTTP 更新源；
   - `crates/rc-android/src/engine.rs` 启动时自动认领飞牛与香港 `rcr1...` 中转码并开启 `public_relays`；
   - `AppUpdater.kt` 读取共享 `latest.json` 的 `android` 字段，支持 `1.5s` 飞牛超时快速降级到香港节点。

---

## 2. 服务端信息与部署路径

### A. 飞牛 NAS（主力节点，非 root `systemd --user` 常驻）
- **内网地址**：`192.168.100.187`（SSH 端口 `22`，用户 `admin`）
- **外网 DDNS**：`lyu5201314.duckdns.org`
- **OpenWrt（`192.168.100.1`）端口映射**：
  - WAN `7843`（`tcp udp`）→ `192.168.100.187:7843`（`reflection='1'`）
  - WAN `7842`（`udp`）→ `192.168.100.187:7842`（`reflection='1'`）
  - WAN `8080`（`tcp`）→ `192.168.100.187:8088`（`reflection='1'`，避开飞牛本地已占用的 8080）
- **部署路径**：
  - 二进制：`/home/admin/desync-relay/rc-relay`
  - 配置：`/home/admin/desync-relay/config.toml`（`public_urls = ["https://lyu5201314.duckdns.org:7843"]`）
  - 更新静态目录：`/var/www/desync/`（由 `desync-update.service` 监听 `8088`）
  - 服务单元：`~/.config/systemd/user/desync-relay.service`、`~/.config/systemd/user/desync-update.service`
- **飞牛 `rcr1` 中转码**：
  ```text
  rcr1BwvT3NQaxFrn6mrCWmWdeKjAuMDtzvrFHA84X3xSDkADHrbQSZFieN9pG4D6qHZvoVqCu7sQoyHRdZ18b4rFXUeBBKmpRFDsB6B6tAS3YpMDdXvEpLVJEepeSZxZC3mJ7k2G9aSXnAHPakBjWiWwQdtE
  ```

### B. 香港云服务器（备用节点）
- **公网 IP / DDNS**：`178.219.5.32` / `lyu6666.duckdns.org`（SSH 端口 `972`，用户 `root`）
- **开放端口（`ufw` + 云安全组）**：`7843/tcp`、`7843/udp`、`7842/udp`、`8080/tcp`
- **部署路径**：
  - 二进制：`/usr/local/bin/rc-relay`
  - 配置：`/etc/rc-relay/config.toml`（`public_urls = ["https://178.219.5.32:7843"]`）
  - 更新静态目录：`/var/www/desync/`（由 `desync-update.service` 监听 `8080`）
  - 服务单元：`/etc/systemd/system/rc-relay.service`、`/etc/systemd/system/desync-update.service`
- **香港 `rcr1` 中转码**：
  ```text
  rcr1m93CMwDea8rswveKP1ybvFzjUyXBuxVNRMA7Fe1Z67X3zYZSxo286Dhdu2G6LMjyHfuCdssxCUJNN4YMRFevj7ubNcSDJY3r9tsdVXQDHFBBsbS5U2WWwcqZoxJwaG51TCTRSjfpok
  ```

---

## 3. 核心避坑指南（血泪经验）

1. **飞牛 `systemd --user` 必须开启 linger**：未执行 `sudo loginctl enable-linger admin` 时，SSH 断开后系统会立刻回收 `user@1000.service` 导致中转和更新服务全部停止。
2. **PowerShell 5.1 写 JSON 必须禁止 UTF-8 BOM**：`Set-Content -Encoding UTF8` 默认写入 BOM（`\xEF\xBB\xBF`），会导致 Rust `serde_json` 解析 `latest.json` 失败。`publish.ps1` 中已强制使用 `[System.IO.UTF8Encoding]::new($false)`。
3. **家宽运营商可能拦截明文 HTTP 8080**：实测家宽公网 `https://101.64.130.214:7843` 外网完全可通，但明文 `http://...:8080` 会被拦截超时。因此客户端必须为飞牛更新源设置 **1.5 秒短超时**，确保快速无感降级到香港节点。
4. **旁路由 / Clash Fake-IP（`198.18.0.0/15`）劫持**：OpenWrt/本机开启 Clash Fake-IP 时，域名会被解析成 `198.18.0.x`。`update.rs` 中已加入香港直连 IP `178.219.5.32:8080` 作为第三级兜底，并开启 `.no_proxy()`。
5. **Windows 下重编被占用 exe**：若 `target\release\Desync.exe` 正在运行导致 `os error 5` 拒绝覆盖，可先将其 `Move-Item` 重命名为 `Desync.old.exe` 再编译，不会中断当前运行窗口。
6. **Cargo 稀疏索引斜杠问题**：本仓库已内置 `.cargo/config.toml`（`sparse+https://rsproxy.cn/index/`），请勿删除。使用 `cargo install` 等全局命令时需加 `--config "d:\NAS\remote-control\.cargo\config.toml"` 覆盖全局损坏配置。
7. **Android Release 签名与工具链**：本机已安装 JDK 17、Gradle 8.11.1、Android SDK（API 35 / NDK 27.2.12479018）及 `cargo-ndk v4.1.2`。Release 签名库位于 `C:\Users\Administrator\.config\remote-control\desync-android.jks` 与 `android-signing.properties`，切勿丢失以免覆盖安装失败。

---

## 4. 一键发布流程

1. 修改根目录 [Cargo.toml](Cargo.toml) 中的 `version = "0.1.x"`（递增版本号）。
2. 在项目根目录执行发布脚本（自动 Release 编译并生成 `dist\Desync.exe` 与无 BOM 的 `dist\latest.json`）：
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\publish.ps1 -Notes "本次更新说明"
   ```
3. **（可选）构建 Android Release APK**：
   ```powershell
   cargo ndk -t arm64-v8a -P 29 -o apps/rc-android/app/src/main/jniLibs build --profile android-dist -p rc-android
   $env:RC_BUILD_VERSION="0.1.0"; gradle --no-daemon -p apps/rc-android :app:assembleRelease
   Copy-Item "apps\rc-android\app\build\outputs\apk\release\Desync-release.apk" "dist\Desync.apk" -Force
   ```
   并在 `dist\latest.json`（无 BOM）中同步更新 `android` 字段（`version`、`code`、`sha256`、`size`、`notes`、`urls`）。
4. 将产物（`Desync.exe`、`Desync.apk`、`latest.json`）上传到两台服务器的 `/var/www/desync/`：
   ```powershell
   # 上传到飞牛 NAS
   scp "D:\NAS\remote-control\dist\Desync.exe" "D:\NAS\remote-control\dist\Desync.apk" "D:\NAS\remote-control\dist\latest.json" admin@192.168.100.187:/var/www/desync/

   # 上传到香港服务器
   scp -P 972 "D:\NAS\remote-control\dist\Desync.exe" "D:\NAS\remote-control\dist\Desync.apk" "D:\NAS\remote-control\dist\latest.json" root@178.219.5.32:/var/www/desync/
   ```
5. **当前双端下载链接（`v0.1.0`）**：
   - 飞牛局域网：`http://192.168.100.187:8088/Desync.exe`、`http://192.168.100.187:8088/Desync.apk`
   - 香港公网（域名/IP）：`http://lyu6666.duckdns.org:8080/Desync.exe` / `Desync.apk`、`http://178.219.5.32:8080/Desync.exe` / `Desync.apk`
6. 已安装的客户端点击「设置 → 关于 → 检查更新」即可自动下载校验并重启升级。

---

## 5. 后续开发指引

- **新对话接手规范**：新会话开始后，请先通读本 `README.md`，再检查 `apps/remote-control/src/`、`apps/rc-android/`、`crates/rc-android/` 与 `Cargo.toml`。
- **常用本地验证命令**：
  - PC 单元测试：`cargo test -p remote-control`
  - PC Release 构建：`cargo build --release -p remote-control`
  - Android 单元测试：`gradle --no-daemon -p apps/rc-android :app:testDebugUnitTest`
  - 交叉编译 Linux `rc-relay`：需配合 `Zig`（`x86_64-linux-musl`）与 `RUSTFLAGS="-C link-self-contained=no"`。
