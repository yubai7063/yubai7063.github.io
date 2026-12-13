---
title: 基于 EasyTier 的异地虚拟组网方法
date: 2026-09-20
tags: [Linux, EasyTier, 组网, 网络]
description: 使用 EasyTier 把分散在不同地点的设备组成同一虚拟局域网，实现免端口映射的异地互访、P2P 直连与子网代理。
cover_ratio: 3/4
cover_color: lavender
cover_quote: 把分散各地的设备拉进同一个虚拟局域网，不再逐个维护端口映射。
draft: false
---

EasyTier 把分散在不同地点的设备加入同一个虚拟局域网，节点之间没有严格的 Server / Client 区分：可以 P2P 直连，也可以经公网节点中继。

如果只是要把某个服务公开到互联网，端口映射方案更直接，见 [基于 frp 的内网穿透方法](/blog/frp-intranet-penetration/)。

---

## 一、基本原理

EasyTier 不做单个服务的公网端口映射，而是：

```text
把多个设备加入同一个虚拟局域网
```

例如：

```text
公网 VPS      10.88.0.1
MacBook       10.88.0.2
Linux Server  10.88.0.3
Windows PC    10.88.0.4
NAS           10.88.0.5
```

虽然这些设备可能位于：

```text
学校
家里
公司
酒店
手机热点
不同城市
```

但网络层面看起来就像在同一个 LAN 中。

---

## 二、网络结构

推荐将公网 VPS 作为：

```text
固定入口节点
+
保底中继节点
```

例如：

```text
                    公网 VPS
                  1.2.3.4
                  10.88.0.1
                       │
             ┌─────────┼─────────┐
             │         │         │
             ▼         ▼         ▼

          MacBook    Linux     Windows
         10.88.0.2  10.88.0.3  10.88.0.4
```

EasyTier 节点之间并没有严格的 Server / Client 区分。

公网 VPS 只是因为公网可达，非常适合作为其他节点最初连接的入口。

---

## 三、公网 VPS 部署 EasyTier

例如规划虚拟网段：

```text
10.88.0.0/24
```

VPS：

```text
10.88.0.1
```

运行：

```bash
sudo easytier-core \
  -i 10.88.0.1 \
  --network-name yubai-net \
  --network-secret 'your-secret' \
  --private-mode true
```

其中：

```text
network-name
→ 虚拟网络名称

network-secret
→ 网络密码

private-mode
→ 只允许当前私有网络节点使用该节点
```

---

## 四、其他设备加入

例如 Mac：

```bash
sudo easytier-core \
  -i 10.88.0.2 \
  --network-name yubai-net \
  --network-secret 'your-secret' \
  -p udp://1.2.3.4:11010
```

Linux：

```bash
sudo easytier-core \
  -i 10.88.0.3 \
  --network-name yubai-net \
  --network-secret 'your-secret' \
  -p udp://1.2.3.4:11010
```

Windows：

```text
10.88.0.4
```

使用相同：

```text
network-name
network-secret
公网 VPS 地址
```

即可加入同一个网络。

---

## 五、组网后如何访问

EasyTier 最大的优势是：

不再需要给每个服务单独做公网端口映射。

例如 Linux Server：

```text
10.88.0.3
```

那么 Mac 可以直接：

```bash
ssh user@10.88.0.3
```

访问 Jupyter：

```text
http://10.88.0.3:8888
```

访问 Web：

```text
http://10.88.0.3:3000
```

访问 PostgreSQL：

```text
10.88.0.3:5432
```

访问 Agent API：

```text
http://10.88.0.3:8080
```

不需要再记住 `6001`、`6002` 这类逐个分配的公网映射端口。

---

## 六、P2P 与中继

虽然所有设备最初都连接公网 VPS：

```text
Mac ──→ VPS
Linux ─→ VPS
```

但 EasyTier 会尝试建立节点之间的 P2P 连接。

如果 NAT 穿透成功：

```text
Mac ←────────→ Linux
       P2P
```

数据就可以直接传输。

如果 P2P 失败：

```text
Mac
 │
 ▼
VPS
 │
 ▼
Linux
```

则通过公网 VPS 中继。

因此 VPS 同时承担：

```text
节点发现
固定入口
保底中继
```

的作用。

---

## 七、虚拟网段规划

EasyTier 的虚拟地址可以自行规划。

例如：

```text
10.88.0.0/24
```

可以设计成：

```text
10.88.0.1   VPS
10.88.0.2   MacBook
10.88.0.3   GPU Server
10.88.0.4   Windows
10.88.0.5   NAS
10.88.0.6   Home Server
```

建议使用：

```text
10.x.x.x
172.16.x.x - 172.31.x.x
192.168.x.x
```

这些私有地址范围。

同时应避免与真实局域网冲突。

例如家里 LAN 已经使用：

```text
192.168.1.0/24
```

那么 EasyTier 最好不要再使用相同网段。

推荐使用比较明显且不常见的网段，例如：

```text
10.88.0.0/24
```

这样很容易识别：

```text
10.88.0.x
= EasyTier 网络
```

---

## 八、课题组服务器的典型用法

如果在课题组 Linux 服务器上安装 EasyTier：

```text
课题组服务器
10.88.0.3
```

即使人在校外：

```text
家里
酒店
手机热点
其他城市
```

只要电脑可以连接互联网，就可以：

```bash
ssh user@10.88.0.3
```

不再要求：

```text
连接校园 Wi-Fi
连接校园 VPN
拥有校园网 IP
服务器拥有公网 IP
```

前提是：

```text
课题组服务器可以主动访问公网
```

并且你有权限安装和运行 EasyTier。

---

## 九、Subnet Proxy

EasyTier 还可以让某一台节点代理整个局域网。

例如：

```text
服务器 A
192.168.10.10
安装 EasyTier

服务器 B
192.168.10.11

服务器 C
192.168.10.12
```

服务器 A 可以把：

```text
192.168.10.0/24
```

发布到 EasyTier 网络。

于是远程 Mac 可以通过 A 访问：

```text
192.168.10.11
192.168.10.12
```

也就是说：

```text
Mac
 │
EasyTier
 │
Server A
 │
课题组 LAN
├── Server B
└── Server C
```

但这种方式相当于把整个局域网接入虚拟网络，应当确认自己有对应网络管理权限。
