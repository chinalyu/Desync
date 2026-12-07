# Desync

基于 Rust 与 `iroh` 打造的低延迟跨平台远程桌面与控制客户端，支持 **Windows（Win7–Win11）** 与 **Android（arm64-v8a）**，采用「P2P 直连优先 + 多节点私有中转容灾 + 自动热更新」架构。

---

## 客户端下载（v0.1.0）

已将最新编译产物直接置于仓库首页根目录，点击下方链接即可下载：

| 平台 | 文件 | 大小 | SHA-256 | 直接下载 |
| :--- | :--- | :--- | :--- | :--- |
| **Windows (x64)** | [Desync.exe](./Desync.exe) | 22.97 MB | `c87ac01fa7582cf51e16303deced92d37cfb3b2680b8ca3ec8569107756aa601` | [下载 Desync.exe](https://github.com/chinalyu/Desync/raw/main/Desync.exe) |
| **Android (arm64-v8a)** | [Desync.apk](./Desync.apk) | 7.10 MB | `4fb640816f6ba9556d3203efc5712327cf550e2d07100f74e17da2bc234c5e11` | [下载 Desync.apk](https://github.com/chinalyu/Desync/raw/main/Desync.apk) |

> **备用高速下载源**：
> - 香港节点：`http://lyu6666.duckdns.org:8080/Desync.exe` / `http://lyu6666.duckdns.org:8080/Desync.apk`
> - 局域网 NAS：`http://192.168.100.187:8088/Desync.exe` / `http://192.168.100.187:8088/Desync.apk`

---

## 核心特性

1. **三节点 Relay 自动打分与切换**
   - 内置飞牛 NAS（主力）与香港服务器（备用）私有中转节点，同时启用官方公共节点（`public_relays = true`）兜底，由底层 `iroh` 自动 PING 测速并按延迟/丢包实时择优。
   - 新设备首次启动时自动认领并保存私有中转配置，无需手动录入。
2. **级联热更新与自替换**
   - 更新检查按「飞牛（1.5s 快速超时）→ 香港 DDNS（6s）→ 香港直连 IP（6s）」三级回退，屏蔽系统代理干扰。
   - Windows 端校验 SHA-256 后自动通过后台脚本完成替换重启；Android 端读取共享 `latest.json` 中的 `android` 元数据自动更新。
3. **断线自动重连**
   - 主控端支持最长 **180 秒** 指数退避重连（`0.5s → 1s → 2s → 4s → 8s`），每次重试自动刷新节点地址与 DNS，可无感扛过路由器重启或公网 IP 变更。
4. **Windows 7 全面兼容**
   - 集成 `YY-Thunks` 兼容层，触控笔注入改为动态加载，在 DXGI 不可用时自动切换为 GDI `BitBlt` 采集。
5. **3D/CAD 操作优化 & 信任设备免确认**
   - 支持中键 + 左键组合拖拽及纯相对位移输入（适配 UG/NX 等 3D 软件视角旋转缩放）。
   - 已加入信任列表的设备可静默直连，陌生连接码设备保留弹窗确认。

---

## 网络架构与节点拓扑

```text
                       ┌──────────────────────────────────┐
                       │   1. 飞牛 NAS（主力私有中转）      │
                       │   lyu5201314.duckdns.org:7843    │
                       │   7842/UDP + 7843/TCP&UDP        │
                       └──────────────────────────────────┘
                                        ▲
  ┌──────────────┐   P2P 直连优先        │ 自动 PING 打分切换   ┌──────────────┐
  │    主控端     │◄────────────────────┼───────────────────►│    被控端     │
  │ PC / Android │                      │                    │  Desync.exe  │
  └──────────────┘                      ▼                    └──────────────┘
                       ┌──────────────────────────────────┐
                       │   2. 香港云服务器（备用私有中转）  │
                       │   178.219.5.32:7843              │
                       │   更新域名 lyu6666.duckdns.org    │
                       └──────────────────────────────────┘
                                        │
                                        ▼
                       ┌──────────────────────────────────┐
                       │   3. iroh 官方公共节点（最终兜底）│
                       │   public_relays = true           │
                       └──────────────────────────────────┘
```

### 服务端部署概览

#### 飞牛 NAS（主力节点）
- **内网地址**：`192.168.100.187`（SSH `22`，用户 `admin`），外网 DDNS `lyu5201314.duckdns.org`
- **端口映射**：WAN `7843` (`tcp/udp`) → `7843`；WAN `7842` (`udp`) → `7842`；WAN `8080` (`tcp`) → `8088`
- **部署路径**：`/home/admin/desync-relay/`、更新目录 `/var/www/desync/`
- **Relay 中转码**：
  ```text
  rcr1BwvT3NQaxFrn6mrCWmWdeKjAuMDtzvrFHA84X3xSDkADHrbQSZFieN9pG4D6qHZvoVqCu7sQoyHRdZ18b4rFXUeBBKmpRFDsB6B6tAS3YpMDdXvEpLVJEepeSZxZC3mJ7k2G9aSXnAHPakBjWiWwQdtE
  ```

#### 香港云服务器（备用节点）
- **公网 IP / DDNS**：`178.219.5.32` / `lyu6666.duckdns.org`（SSH `972`，用户 `root`）
- **开放端口**：`7843/tcp`、`7843/udp`、`7842/udp`、`8080/tcp`
- **部署路径**：`/usr/local/bin/rc-relay`、`/etc/rc-relay/config.toml`、更新目录 `/var/www/desync/`
- **Relay 中转码**：
  ```text
  rcr1m93CMwDea8rswveKP1ybvFzjUyXBuxVNRMA7Fe1Z67X3zYZSxo286Dhdu2G6LMjyHfuCdssxCUJNN4YMRFevj7ubNcSDJY3r9tsdVXQDHFBBsbS5U2WWwcqZoxJwaG51TCTRSjfpok
  ```

---

## 构建与发布指南

### 本地开发与测试
- **PC 单元测试**：`cargo test -p remote-control`
- **PC Release 构建**：`cargo build --release -p remote-control`
- **Android 单元测试**：`gradle --no-daemon -p apps/rc-android :app:testDebugUnitTest`
- **Android Release 构建**：
  ```powershell
  cargo ndk -t arm64-v8a -P 29 -o apps/rc-android/app/src/main/jniLibs build --profile android-dist -p rc-android
  $env:RC_BUILD_VERSION="0.1.0"; gradle --no-daemon -p apps/rc-android :app:assembleRelease
  ```

### 一键打包与服务器同步
1. 在 `Cargo.toml` 递增版本号后运行发布脚本生成 `dist\Desync.exe` 与无 BOM 的 `dist\latest.json`：
   ```powershell
   powershell -ExecutionPolicy Bypass -File .\publish.ps1 -Notes "版本更新说明"
   ```
2. 如更新了 Android 端，将 `Desync-release.apk` 复制为 `dist\Desync.apk` 并更新 `latest.json` 中的 `android` 字段，同时同步根目录的 `Desync.exe` 与 `Desync.apk`。
3. 上传至两台服务器的 `/var/www/desync/`：
   ```powershell
   scp "dist\Desync.exe" "dist\Desync.apk" "dist\latest.json" admin@192.168.100.187:/var/www/desync/
   scp -P 972 "dist\Desync.exe" "dist\Desync.apk" "dist\latest.json" root@178.219.5.32:/var/www/desync/
   ```

---

## 运维注意事项

- **飞牛 `systemd --user` 常驻**：需保持 `sudo loginctl enable-linger admin`，避免断开 SSH 后用户级服务被回收。
- **JSON 编码要求**：`latest.json` 必须使用 **UTF-8 无 BOM** 编码（`publish.ps1` 已处理），否则客户端解析会失败。
- **家宽 8080 端口限制**：部分运营商拦截入站明文 `8080` 端口，客户端已设置飞牛源 1.5s 超时快速切换至香港源。
- **Clash Fake-IP 兜底**：更新逻辑内置直连 IP `178.219.5.32:8080` 与 `.no_proxy()`，防止旁路由 DNS 劫持影响更新。
- **Android 签名库**：Release 签名文件位于 `C:\Users\Administrator\.config\remote-control\desync-android.jks`，后续发版需沿用同一签名以支持覆盖升级。
