---
title: 基于 frp 的内网穿透方法
date: 2026-09-20
tags: [Linux, frp, 内网穿透, 网络]
description: 使用 frp 的 frps 与 frpc 把内网服务映射到公网服务器端口，实现 SSH、Web 等服务的公网访问，并对比 frp 与 EasyTier 的适用场景。
cover_ratio: 4/5
cover_color: apricot
cover_quote: EasyTier 搭私有基础网络，frp 负责把需要公开的服务映射到公网。
draft: false
---

frp 由公网服务器上的 `frps` 与内网设备上的 `frpc` 组成：`frpc` 主动连接 `frps`，把内网服务映射到公网服务器的指定端口，外部即可通过「公网 IP + 端口」访问该服务。

如果需要让自己的多台设备长期互联，而不是把单个服务公开到互联网，异地组网方案更合适，见 [基于 EasyTier 的异地虚拟组网方法](/blog/easytier-virtual-network/)。

---

## 一、基本原理

frp 分为两个程序：

```text
frps = frp server
frpc = frp client
```

其中：

```text
公网服务器
运行 frps

内网设备
运行 frpc
```

内网设备上的 `frpc` 主动连接公网服务器上的 `frps`，然后将本地服务映射到公网服务器指定端口。

例如：

```text
公网 VPS
IP: 1.2.3.4
frps:7000

        ↑
        │ frp 隧道
        │

内网 Linux
frpc
SSH :22
```

可以配置为：

```text
公网 1.2.3.4:6001
        ↓
内网 Linux:22
```

于是外部可以通过：

```bash
ssh -p 6001 user@1.2.3.4
```

访问内网服务器。

---

## 二、部署 frps

假设已经从 frp Release 下载并解压。

目录中通常包含：

```text
frps
frpc
frps.toml
frpc.toml
```

将 `frps` 安装到：

```bash
sudo cp frps /usr/local/bin/frps
sudo chmod +x /usr/local/bin/frps
```

创建配置目录：

```bash
sudo mkdir -p /etc/frp
```

创建：

```text
/etc/frp/frps.toml
```

例如：

```toml
bindPort = 7000

auth.method = "token"
auth.token = "your-secret-token"

allowPorts = [
    { start = 6000, end = 6999 }
]
```

含义：

```text
7000
→ frpc 与 frps 通信

6000-6999
→ 允许 frpc 使用的公网映射端口
```

测试启动：

```bash
sudo frps -c /etc/frp/frps.toml
```

---

## 三、使用 systemd 常驻运行 frps

创建：

```text
/etc/systemd/system/frps.service
```

内容：

```ini
[Unit]
Description=FRP Server
After=network.target
Wants=network.target

[Service]
Type=simple
ExecStart=/usr/local/bin/frps -c /etc/frp/frps.toml
Restart=on-failure
RestartSec=5s

[Install]
WantedBy=multi-user.target
```

加载并启动：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now frps
```

查看状态：

```bash
sudo systemctl status frps
```

查看日志：

```bash
journalctl -u frps -f
```

---

## 四、部署 frpc

假设某台内网 Linux 的 SSH 服务运行在：

```text
localhost:22
```

创建：

```text
frpc.toml
```

配置：

```toml
serverAddr = "1.2.3.4"
serverPort = 7000

auth.method = "token"
auth.token = "your-secret-token"

[[proxies]]
name = "linux-ssh"
type = "tcp"

localIP = "127.0.0.1"
localPort = 22

remotePort = 6001
```

启动：

```bash
./frpc -c ./frpc.toml
```

此时：

```text
公网服务器:6001
        ↓
      frps
        ↓
      frpc
        ↓
内网 Linux:22
```

外部使用：

```bash
ssh -p 6001 user@1.2.3.4
```

即可访问。

---

## 五、映射多个服务

例如内网服务器存在：

```text
SSH       :22
Web       :3000
Jupyter   :8888
```

可以配置：

```toml
[[proxies]]
name = "ssh"
type = "tcp"
localIP = "127.0.0.1"
localPort = 22
remotePort = 6001

[[proxies]]
name = "web"
type = "tcp"
localIP = "127.0.0.1"
localPort = 3000
remotePort = 6002

[[proxies]]
name = "jupyter"
type = "tcp"
localIP = "127.0.0.1"
localPort = 8888
remotePort = 6003
```

最终：

```text
公网 :6001 → 内网 :22
公网 :6002 → 内网 :3000
公网 :6003 → 内网 :8888
```

---

## 六、特点

frp 更适合：

```text
SSH
Web 服务
API
Webhook
Jupyter
游戏服务器
临时服务发布
```

核心特点是：

```text
公网端口
    ↓
映射
    ↓
内网服务
```

如果有很多设备、很多服务，就需要维护较多端口映射。

---

## 七、与 EasyTier 的区别

本节及以下三节对比两种方案，EasyTier 的部署与用法见 [基于 EasyTier 的异地虚拟组网方法](/blog/easytier-virtual-network/)。

|项目|frp|EasyTier|
|---|---|---|
|核心|端口映射|虚拟局域网|
|模型|Server / Client|对等节点|
|公网 VPS|通常需要|推荐但非强制|
|P2P|不是主要模式|支持|
|SSH|公网 IP + 映射端口|虚拟 IP|
|Web|每个服务映射|直接虚拟 IP + 原端口|
|多设备|配置较多|很自然|
|多服务|每个服务配置 proxy|不需要单独配置|
|公网公开服务|很适合|不是主要用途|
|私有设备互联|可以|非常适合|

---

## 八、如何选择

如果需求是：

```text
把某个服务公开出去
```

例如：

```text
Web
Webhook
SSH
游戏服务
API
```

使用：

```text
frp
```

比较自然。

如果需求是：

```text
让自己的多台设备长期互联
```

例如：

```text
MacBook
课题组服务器
家里服务器
NAS
Windows
公网 VPS
```

使用：

```text
EasyTier
```

更加合适。

---

## 九、推荐组合

实际上二者并不冲突。

可以采用：

```text
EasyTier
→ 私有基础网络

frp
→ 需要公开给互联网的服务
```

例如：

```text
              Internet
                  │
               VPS
            EasyTier
          /     │      \
         /      │       \
      Mac      NAS     GPU Server
                │
            私有服务

某个 Web 服务需要公开
                │
               frp
                │
             Internet
```

这样：

```text
SSH
数据库
NAS
Jupyter
内部 API
```

全部放在 EasyTier 私网中。

只有：

```text
公开 Web
Webhook
临时 Demo
外部 API
```

才通过 frp 暴露出去。

---

## 十、一个比较理想的个人网络结构

```text
                       Internet
                           │
                    ┌──────▼──────┐
                    │ 公网 VPS     │
                    │             │
                    │ EasyTier    │
                    │ 10.88.0.1   │
                    │             │
                    │ frps        │
                    └──────┬──────┘
                           │
             ┌─────────────┼─────────────┐
             │             │             │
             ▼             ▼             ▼

          MacBook          NAS        GPU Server
         10.88.0.2      10.88.0.4     10.88.0.3
             │             │             │
          开发终端       文件/服务       训练/推理
                       Docker
                       Git
                       Agent
                       Database
```

整体可以理解为：

```text
VPS
→ 公网入口 + 中继

EasyTier
→ 私有网络基础设施

NAS
→ 24 小时服务 + 存储

GPU Server
→ 计算节点

MacBook
→ 开发和控制终端

frp
→ 必要时将指定服务发布到公网
```

最终得到的其实已经不仅仅是“内网穿透”，而是一套属于自己的小型私有网络基础设施。
