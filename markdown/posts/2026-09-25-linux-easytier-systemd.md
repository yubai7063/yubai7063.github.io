---
title: Linux 上配置 EasyTier 并设置 systemd 常驻
date: 2026-09-25
tags: [Linux, EasyTier, systemd, 组网]
description: 在 Linux 上按统一目录约定安装 EasyTier，使用 systemd 设置开机自启动与后台常驻，并配置跨网络虚拟组网和子网代理。
cover_ratio: 4/5
cover_color: lavender
cover_quote: /opt 放程序、/etc 放配置、systemd 管常驻，一套标准的 Linux 虚拟组网落地。
draft: false
---

EasyTier 是一个去中心化的虚拟组网工具。多个节点使用相同的网络名称和网络密钥加入同一个虚拟网络后，可以通过 EasyTier 分配的虚拟 IP 互相访问；节点之间优先尝试 P2P，失败时再通过可达节点中继。

本文采用 [Linux 手动安装软件的标准路径与安装流程](/blog/linux-manual-software-install-paths/) 中的目录布局：程序放 `/opt`，命令入口放 `/usr/local/bin`，配置放 `/etc/easytier`，systemd 单元放 `/etc/systemd/system`。

> **提示：密钥不要写进公开笔记或命令历史**
> 下面的 `NETWORK_SECRET` 只是占位符。实际使用时应换成随机且足够长的密钥，并限制配置文件权限。

## 1. 规划网络

先为 EasyTier 单独规划一个不与现有局域网冲突的私有网段：

~~~text
EasyTier 网络：10.88.0.0/24
Linux 节点 A：10.88.0.1
Linux 节点 B：10.88.0.2
笔记本：      10.88.0.3
~~~

所有节点使用相同的 `network_name` 和 `network_secret`；每个节点的 `ipv4` 必须唯一。不要使用 `default` 这类容易冲突的值。

## 2. 下载并安装 Linux 二进制

从 [EasyTier Releases](https://github.com/EasyTier/EasyTier/releases) 下载与 CPU 架构匹配的 Linux Release。下面以 `x86_64` 和占位版本 `VERSION` 为例。

~~~bash
VERSION='vX.Y.Z' # 替换为要安装的 Release 版本
ARCH='x86_64' # 按服务器 CPU 架构修改
WORKDIR="$(mktemp -d)" # 创建临时安装目录
cd "$WORKDIR" # 进入临时目录
curl -fL -o easytier.zip \
  "https://github.com/EasyTier/EasyTier/releases/download/$VERSION/easytier-linux-$ARCH-$VERSION.zip"
unzip easytier.zip # 解压 Release 压缩包
~~~

确认解压目录中包含 `easytier-core` 和 `easytier-cli`，再安装：

~~~bash
sudo install -d -m 0755 /opt/easytier # 创建程序目录
sudo cp -a easytier-linux-$ARCH/. /opt/easytier/ # 安装程序文件
sudo install -m 0755 /opt/easytier/easytier-core /opt/easytier/easytier-cli # 确保二进制可执行
sudo ln -sfn /opt/easytier/easytier-core /usr/local/bin/easytier-core # 创建命令入口
sudo ln -sfn /opt/easytier/easytier-cli /usr/local/bin/easytier-cli # 创建 CLI 入口
easytier-core --version # 检查核心程序
easytier-cli --help # 检查 CLI 是否可用
rm -rf "$WORKDIR" # 清理临时文件
~~~

如果 Release 解压后多了一层目录，先用 `find` 找到两个二进制，再替换 `cp` 命令中的实际路径。

## 3. 创建配置

~~~bash
sudo install -d -m 0700 /etc/easytier # 创建配置目录并限制权限
sudoedit /etc/easytier/easytier.toml # 创建或编辑配置文件
~~~

一个加入虚拟网络、并连接固定入口节点的配置示例：

~~~toml
instance_name = "linux-node-a"
ipv4 = "10.88.0.1"
dhcp = false
listeners = [
    "tcp://0.0.0.0:11010",
    "udp://0.0.0.0:11010",
]

[[peer]]
uri = "tcp://PUBLIC_NODE_IP:11010"

[network_identity]
network_name = "my-private-network"
network_secret = "REPLACE_WITH_A_RANDOM_SECRET"

[flags]
enable_encryption = true
disable_p2p = false
~~~

`ipv4` 是本机虚拟地址；`peer` 是初始连接入口；`11010` 需要在云安全组和主机防火墙中按需放行 TCP、UDP。不同版本的配置字段可能变化，写入服务前用 `easytier-core --help` 和当前 Release 文档核对。

~~~bash
sudo chown root:root /etc/easytier/easytier.toml # 设置配置文件属主
sudo chmod 0600 /etc/easytier/easytier.toml # 仅 root 可读写网络密钥
~~~

## 4. systemd 开机自启动与后台常驻

创建 `/etc/systemd/system/easytier.service`：

~~~ini
[Unit]
Description=EasyTier Virtual Network
Wants=network-online.target
After=network-online.target

[Service]
Type=simple
ExecStart=/opt/easytier/easytier-core \
    -c /etc/easytier/easytier.toml \
    --rpc-portal 127.0.0.1:15888
Restart=on-failure
RestartSec=5
LimitNOFILE=1048576

[Install]
WantedBy=multi-user.target
~~~

RPC 只监听 `127.0.0.1`，避免把管理接口暴露到公网。

~~~bash
sudo systemctl daemon-reload # 重新加载 systemd 单元
sudo systemctl enable --now easytier.service # 设置开机自启并立即启动
systemctl status easytier.service # 查看服务状态
journalctl -u easytier.service -f # 实时查看服务日志
~~~

常用操作：

~~~bash
sudo systemctl restart easytier.service # 重启服务
sudo systemctl stop easytier.service # 停止服务
sudo systemctl disable easytier.service # 取消开机自启
~~~

## 5. 加入虚拟网络

其他节点复制相同的 `network_name` 和 `network_secret`，只修改节点名与虚拟 IP：

~~~toml
instance_name = "linux-node-b"
ipv4 = "10.88.0.2"
dhcp = false

[[peer]]
uri = "tcp://PUBLIC_NODE_IP:11010"

[network_identity]
network_name = "my-private-network"
network_secret = "REPLACE_WITH_A_RANDOM_SECRET"
~~~

启动后直接通过 EasyTier 虚拟 IP 访问：

~~~bash
ping 10.88.0.1 # 测试虚拟网络连通性
ssh user@10.88.0.1 # 通过虚拟 IP 登录另一节点
curl http://10.88.0.1:8080 # 访问另一节点上的 HTTP 服务
~~~

EasyTier 没有必须固定的 Server / Client 角色。公网可达节点可以作为初始入口和中继。

## 6. 检查节点和路由

~~~bash
easytier-cli node # 查看本机节点信息
easytier-cli peer # 查看节点连接和 P2P/中继状态
easytier-cli route # 查看虚拟网络和代理子网
ip addr # 查看虚拟网卡与地址
ip route # 查看本机路由表
ss -lntup | grep -E '11010|15888' # 检查监听端口
~~~

重点观察 `peer` 中是否出现其他节点、连接是 `p2p` 还是中继、`route` 中是否出现预期网段，以及虚拟网卡是否获得 `10.88.0.x` 地址。故障时检查主机防火墙、云安全组、网段冲突和 `journalctl -u easytier.service`。

## 7. 配置子网代理

如果 Node B 能访问自己的局域网 `192.168.10.0/24`，可以让其他 EasyTier 节点通过 Node B 访问这个子网：

~~~bash
sudo easytier-core \
  -i 10.88.0.2 \
  -n 192.168.10.0/24 \
  --network-name my-private-network \
  --network-secret 'REPLACE_WITH_A_RANDOM_SECRET' \
  -p tcp://PUBLIC_NODE_IP:11010 # 发布局域网子网并连接入口节点
~~~

`-n` 用于发布可达的代理子网。启用前确认 Node B 能访问该网段、已开启 IP 转发、局域网有返回 EasyTier 网段的路由或配置了 SNAT，并且代理网段没有冲突。

~~~bash
easytier-cli route # 确认子网路由已同步
ping 192.168.10.1 # 测试被代理局域网的设备
~~~

## 8. 升级与回滚

升级时把新 Release 放到新版本目录，保留旧版本：

~~~text
/opt/easytier/2.6.4/
/opt/easytier/2.7.0/
/opt/easytier/current -> 2.7.0
~~~

让 `/usr/local/bin/easytier-core` 和 `easytier-cli` 指向新版本，重启服务并检查 `easytier-cli peer`。出现问题时把软链接切回旧目录即可回滚。

## 相关文章

- [Linux 手动安装软件的标准路径与安装流程](/blog/linux-manual-software-install-paths/)
- [macOS 上按需运行 EasyTier 的最小安装与配置](/blog/macos-easytier-minimal-setup/)
- [macOS 上 EasyTier 与 Stash 共存的网卡绑定配置](/blog/macos-easytier-stash-interface-binding/)

## 参考资料

- [EasyTier 官方仓库](https://github.com/EasyTier/EasyTier)
- [EasyTier 官方 README](https://github.com/EasyTier/EasyTier/blob/main/README.md)
- [EasyTier 配置模型](https://github.com/EasyTier/EasyTier/blob/main/easytier-core/src/config/toml.rs)
