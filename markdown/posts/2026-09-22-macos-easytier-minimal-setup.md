---
title: macOS 上按需运行 EasyTier 的最小安装与配置
date: 2026-09-22
tags: [macOS, EasyTier, 组网, 命令行]
description: 在 macOS 上不装 GUI、不配置 launchd 常驻，只用解压出来的 easytier-core、一个 config.toml 和一条 shell 函数按需加入 EasyTier 虚拟网络。
cover_ratio: 4/5
cover_color: sand
cover_quote: 不装 GUI、不设常驻：需要组网时敲一句 et，用完 Ctrl + C 退出。
draft: false
---

Mac 通常只是偶尔需要加入 EasyTier 虚拟网络，更接近“临时开一下”，而不是长期在线的服务节点。因此这里不安装 GUI、不配置 LaunchDaemon，也不让 EasyTier 开机自启：需要组网时手动启动，用完 Ctrl + C 退出。

服务器端常驻部署见 [Linux 上配置 EasyTier 并设置 systemd 常驻](/blog/linux-easytier-systemd/)；如果同时使用 Stash，可继续参考 [macOS 上 EasyTier 与 Stash 共存的网卡绑定配置](/blog/macos-easytier-stash-interface-binding/)。本篇只处理 macOS 客户端的安装位置、配置文件与启动方式。

## 一、解除 Gatekeeper 警告

首次直接运行从 GitHub Release 下载的 `easytier-core`，macOS 会弹窗提示：

```text
Apple 无法验证 “easytier-core” 是否包含可能危害 Mac 安全或泄露隐私的恶意软件。
```

这不是 EasyTier 运行出错，而是二进制没有经过 Apple 签名与公证，并且下载后带有 `com.apple.quarantine` 隔离属性。

确认压缩包来自 EasyTier 官方 Release 后，移除该文件的隔离标记即可：

```bash
chmod +x easytier-core
xattr -d com.apple.quarantine easytier-core
```

如果解压目录里的 `easytier-core`、`easytier-cli`、`easytier-web` 都会用到，可以整目录一起处理：

```bash
xattr -dr com.apple.quarantine ~/Downloads/easytier-macos-aarch64
```

也可以在「系统设置 → 隐私与安全性」中对被拦截的程序点击「仍要打开」。不要为了一个命令行工具去全局关闭 Gatekeeper：

```bash
sudo spctl --master-disable
```

只对 EasyTier 自己的二进制解除隔离就够了。

## 二、最小安装布局

不写系统服务，也不往 `/usr/local/bin` 复制，只在用户目录下放两样东西：

```text
~/.local/bin/
├── easytier-core
└── easytier-cli

~/.config/easytier/
└── config.toml
```

`easytier-core` 负责拉起虚拟网络，`easytier-cli` 用于查看节点、邻居与路由状态。可执行文件与配置文件分开存放，升级时只替换 `~/.local/bin` 下的二进制，配置不受影响。

```bash
mkdir -p ~/.local/bin
mkdir -p ~/.config/easytier

cp easytier-core ~/.local/bin/
cp easytier-cli ~/.local/bin/

chmod +x ~/.local/bin/easytier-core
chmod +x ~/.local/bin/easytier-cli

xattr -d com.apple.quarantine ~/.local/bin/easytier-core 2>/dev/null
xattr -d com.apple.quarantine ~/.local/bin/easytier-cli 2>/dev/null
```

确认 `~/.local/bin` 在 PATH 中：

```bash
echo $PATH
```

若没有，在 `~/.zshrc` 中追加一行：

```bash
export PATH="$HOME/.local/bin:$PATH"
```

重新加载后验证：

```bash
source ~/.zshrc
easytier-core --version
```

安装到这里就结束了：没有开机启动项，也没有后台进程。

## 三、配置加入网络

把网络身份和入口节点写在 `~/.config/easytier/config.toml` 里，说清三件事即可：加入哪个虚拟网络、使用什么密钥、先连接哪个节点。

```toml
instance_name = "macbook"
hostname = "macbook"
dhcp = true

[network_identity]
network_name = "yubai-net"
network_secret = "your-secret"

[[peer]]
uri = "tcp://1.2.3.4:11010"
```

- `network_name` 与 `network_secret` 必须与公网入口节点上的配置完全一致，否则无法加入同一个虚拟网络；
- `[[peer]]` 填公网入口节点的地址，服务器若同时监听 UDP，可以再补一条 `uri = "udp://1.2.3.4:11010"`；
- `dhcp = true` 表示虚拟地址由 EasyTier 自动分配。

配置文件里含有网络密码，属于私有信息：只保存在本机 `~/.config/easytier/`，不进入仓库，也不写进任何公开笔记。

### DHCP 还是固定地址

先跑通连通性时可以先用 DHCP。EasyTier 官方文档说明，DHCP 模式默认从 `10.126.126.0/24` 网段分配地址，也可以用 `-i 10.11.11.0/24` 指定其他网段；官方 README 里「无共享节点」的示例则是手工写 `-i 10.144.144.1`，落在 `10.144.144.0/24`。也就是说官方示例本身用了两套网段：DHCP 默认 `10.126.126.0/24`，手工示例 `10.144.144.0/24`。

如果要让 Mac 每次加入都拿到同一个地址，去掉 `dhcp` 那一行，改为显式声明：

```toml
instance_name = "macbook"
hostname = "macbook"
ipv4 = "10.88.0.2/24"

[network_identity]
network_name = "yubai-net"
network_secret = "your-secret"

[[peer]]
uri = "tcp://1.2.3.4:11010"
```

固定地址对经常需要 ssh、或者要访问固定服务的设备更方便。以下示例沿用 `10.88.0.0/24` 规划（自定义部署规划，并非 EasyTier 默认网段）：

| 虚拟地址 | 设备 |
| --- | --- |
| 10.88.0.1 | 公网 VPS（入口与中继） |
| 10.88.0.2 | MacBook |
| 10.88.0.3 | GPU / 课题组服务器 |
| 10.88.0.4 | Windows |
| 10.88.0.5 | NAS |

实际使用哪一段地址以部署时的规划为准，但不要与本机真实局域网的网段冲突。

## 四、启动与退出

启动需要管理员权限，因为 EasyTier 要创建虚拟网卡：

```bash
sudo easytier-core -c ~/.config/easytier/config.toml
```

终端保持前台运行就表示处于组网状态，虚拟网络随进程存在。不用时按 Ctrl + C，进程退出，虚拟网卡一并消失。

如果不想每次都敲路径，可以在 `~/.zshrc` 里加一个函数：

```bash
et() {
    sudo easytier-core -c "$HOME/.config/easytier/config.toml"
}
```

重新加载以后，加入网络只需要一条命令：

```bash
source ~/.zshrc
et
```

整体节奏是：需要组网 → 打开终端 → `et` → 用完 Ctrl + C。

## 五、查看状态

另开一个终端，用 `easytier-cli` 检查当前状态：

```bash
easytier-cli node    # 本节点信息与虚拟 IP
easytier-cli peer    # 已连接的邻居节点
easytier-cli route   # 路由表
```

## 六、和服务器端的差异

同一套软件在两类设备上的用法并不相同：

| 维度 | 公网服务器 | macOS 客户端 |
| --- | --- | --- |
| 运行方式 | systemd 常驻 | 手动前台启动 |
| 生命周期 | 随系统启动 | 按需启动，Ctrl + C 结束 |
| 配置文件 | `/etc/easytier/easytier.toml` | `~/.config/easytier/config.toml` |
| 二进制位置 | `/opt/easytier` 加 `/usr/local/bin` 软链 | `~/.local/bin` |
| 主要作用 | 入口、节点发现、保底中继 | 临时加入网络访问其他节点 |

服务器端适合 systemd 托管，是因为它要长期提供入口与中继；Mac 只是客户端，按需启动更省事，也不用在闲置时多出一张常驻虚拟网卡。

## 待确认

- EasyTier 的 TOML 字段随版本变化，落地前用 `easytier-core --help` 或官方文档核对 `network_identity`、`peer`、`dhcp` 与 `ipv4` 的当前写法；
- `easytier-core --help` 中 `-d` 的说明写的是「默认从 10.0.0.1 开始」，与官方文档给出的 DHCP 默认网段 `10.126.126.0/24` 不一致；两者冲突时以文档和实际 `easytier-cli peer` 输出为准；
- 如果之后出现需要长期从其他设备访问这台 Mac 的场景，再评估是否改成 launchd 常驻。

---

本篇整理自一次关于 macOS 上运行 EasyTier 的实践记录，配置结构与命令以 EasyTier 官方文档和 GitHub Release 的说明为准；官方示例网段见 [快速组网](https://easytier.cn/guide/network/quick-networking.html)，配置文件用法见 [配置文件](https://easytier.cn/guide/network/config-file.html)。
