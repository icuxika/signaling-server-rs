# Signaling Server (Rust)

基于 Rust + Tokio + Axum 实现的 WebRTC 信令服务器，用于在 WebRTC 客户端之间传递信令消息。

## 项目简介

本项目是 [Java signaling-server](./ReferenceProjects/signaling-server) 的 Rust 重实现版本，保持完全兼容的 WebSocket 协议和消息格式。相比 Java 版本，Rust 实现具有以下优势：

- 🚀 **更低内存占用** - 无 JVM 开销，内存占用更小
- ⚡ **更高并发性能** - Tokio 异步运行时，高效处理大量连接
- 🔒 **内存安全** - Rust 编译时保证内存安全，无数据竞争
- 📦 **单文件部署** - 编译为单一二进制文件，无需运行时环境

## 功能特性

- ✅ WebSocket 连接管理
- ✅ 握手认证（token + clientType 参数）
- ✅ 会话管理（支持同一用户多设备登录）
- ✅ 消息转发（点对点）
- ✅ 在线用户广播
- ✅ 心跳检测（Ping/Pong）
- ✅ 跨域支持（CORS）

## 技术栈

| 组件       | 技术               | 说明                                  |
| ---------- | ------------------ | ------------------------------------- |
| 异步运行时 | Tokio              | Rust 标准异步运行时                   |
| Web 框架   | Axum               | 基于 Tower/Hyper，内置 WebSocket 支持 |
| 序列化     | serde + serde_json | JSON 序列化/反序列化                  |
| 日志       | tracing            | 结构化日志                            |
| 并发存储   | DashMap            | 线程安全的 HashMap                    |

## 项目结构

```
signaling-server-rs/
├── Cargo.toml              # 项目配置
├── src/
│   ├── main.rs             # 程序入口
│   ├── config.rs           # 配置管理
│   ├── error.rs            # 错误类型定义
│   ├── handler/
│   │   ├── mod.rs
│   │   └── websocket.rs    # WebSocket 处理器
│   ├── session/
│   │   ├── mod.rs
│   │   ├── manager.rs      # 会话管理器
│   │   └── manageable.rs   # 可管理会话
│   ├── message/
│   │   ├── mod.rs
│   │   └── types.rs        # 消息类型定义
│   └── heartbeat/
│       └── mod.rs          # 心跳检测
└── ReferenceProjects/      # 参考 Java 项目
```

[Java版信令服务器](https://github.com/icuxika/signaling-server)

## 快速开始

### 环境要求

- Rust 1.70+ (推荐使用 rustup 安装)
- Cargo

### 编译运行

```bash
# 开发模式运行
cargo run

# 发布模式编译（优化性能）
cargo build --release

# 运行发布版本
./target/release/signaling-server-rs
```

### macOS 编译到`x86_64-unknown-linux-musl`

注意项目目录下的配置文件内容`.cargo/config.toml`

```bash
# 安装macOS-Linux跨平台编译器
brew install filosottile/musl-cross/musl-cross
cargo build --release --target x86_64-unknown-linux-musl
```

### 配置

通过环境变量配置服务器：

| 环境变量                  | 说明               | 默认值 |
| ------------------------- | ------------------ | ------ |
| `SERVER_PORT`             | 服务器监听端口     | `5010` |
| `HEARTBEAT_INTERVAL_SECS` | 心跳检测间隔（秒） | `30`   |

示例：

```bash
# 自定义端口和心跳间隔
SERVER_PORT=8080 HEARTBEAT_INTERVAL_SECS=60 cargo run
```

## WebSocket 协议

### 连接地址

```
ws://localhost:5010/websocket?token=<token>&clientType=<clientType>
```

### 参数说明

| 参数         | 类型    | 必填 | 说明       |
| ------------ | ------- | ---- | ---------- |
| `token`      | String  | 是   | 认证令牌   |
| `clientType` | Integer | 是   | 客户端类型 |

### 消息格式

所有消息均为 JSON 格式：

```json
{
  "senderId": 1,
  "receiverId": 2,
  "content": "消息内容",
  "type": 11
}
```

### 消息类型

| Code | 类型                         | 说明                       |
| ---- | ---------------------------- | -------------------------- |
| 0    | AFTER_CONNECTION_ESTABLISHED | 建立连接后发送在线用户列表 |
| 1    | UPDATE_ONLINE_USER           | 更新在线用户列表           |
| 11   | SEND_LOCAL_DESCRIPTION       | 发送本地描述 (SDP Offer)   |
| 12   | RECEIVE_LOCAL_DESCRIPTION    | 接收本地描述 (SDP Answer)  |
| 13   | SEND_CANDIDATE               | 传递 ICE Candidate         |

## WebRTC 信令流程

```
客户端A                      信令服务器                      客户端B
   |                            |                            |
   |--- 连接 WebSocket -------->|                            |
   |<-- 在线用户列表 -----------|                            |
   |                            |<--- 连接 WebSocket --------|
   |<-- 更新在线用户 -----------|<--- 在线用户列表 ----------|
   |                            |                            |
   |--- SDP Offer (type=11) --->|--- 转发 ------------------>|
   |--- ICE Candidate (type=13)->|--- 转发 ------------------>|
   |                            |                            |
   |<-- 转发 -------------------|<-- SDP Answer (type=12) ---|
   |<-- 转发 -------------------|<-- ICE Candidate (type=13)-|
   |                            |                            |
   |<========= WebRTC P2P 连接建立 =========>|
```

## 心跳机制

服务器每隔一定时间（默认 30 秒）向所有客户端发送 Ping 帧：

- 客户端收到 Ping 后应回复 Pong
- 如果连续 3 次 Ping 未收到 Pong 响应，服务器将关闭连接

## 开发指南

### 代码规范

```bash
# 格式化代码
cargo fmt

# 代码检查
cargo clippy
```

### 日志级别

通过环境变量设置日志级别：

```bash
# 设置为 DEBUG 级别
RUST_LOG=debug cargo run

# 只显示特定模块的日志
RUST_LOG=signaling_server_rs=debug cargo run
```

## 性能对比

| 指标       | Java 版本     | Rust 版本    |
| ---------- | ------------- | ------------ |
| 内存占用   | ~100MB+ (JVM) | ~10MB        |
| 启动时间   | ~2-3s         | <100ms       |
| 二进制大小 | 需 JRE        | 单文件 ~10MB |

## 许可证

MIT License

## 参考

- [WebRTC API - MDN](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API)
- [Axum 文档](https://docs.rs/axum)
- [Tokio 文档](https://docs.rs/tokio)
