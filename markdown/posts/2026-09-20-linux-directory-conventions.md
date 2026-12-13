---
title: Linux 常用目录约定
date: 2026-09-20
tags: [Linux, 运维, systemd, 开发环境]
description: 手动部署 Mihomo、frp、EasyTier 等常驻服务时，程序本体、配置文件与 systemd 单元分别应该放在哪个目录。
cover_ratio: 4/5
cover_color: sage
cover_quote: /usr/local/bin 放程序，/etc 放配置，/etc/systemd/system 管常驻。
draft: false
---

在 Ubuntu / Linux 上手动部署一个长期运行的服务时，例如 Mihomo、[frp](/blog/frp-intranet-penetration/)、[EasyTier](/blog/easytier-virtual-network/)，或者自己写的 Node / Java / Python 服务、Bot、Agent，通常会涉及下面几个目录。

一句话分工：

```text
/usr/local/bin        = 程序放哪里
/etc                  = 程序怎么配置
/etc/systemd/system   = 程序怎么常驻运行
```

## `/usr/bin/`

主要存放由系统或包管理器安装的可执行程序：

```text
/usr/bin/python3
/usr/bin/curl
/usr/bin/git
```

一般由 `apt`、`dpkg` 等包管理器维护，因此不建议自己手动往这里复制程序。

```text
/usr/bin
= 系统安装的软件命令
```

## `/usr/local/bin/`

主要存放管理员自己手动安装的可执行程序。例如手动下载的：

```text
mihomo
frpc
frps
easytier-core
```

可以放到：

```text
/usr/local/bin/mihomo
/usr/local/bin/frpc
/usr/local/bin/frps
/usr/local/bin/easytier-core
```

因为 `/usr/local/bin` 通常已经包含在 `$PATH` 中，所以可以直接执行：

```bash
mihomo -v
frpc -v
easytier-core --help
```

```text
/usr/bin
→ 系统给我的命令

/usr/local/bin
→ 我自己装的命令
```

对于只有一个或几个二进制文件的小型程序，优先考虑 `/usr/local/bin/`。

## `/opt/`

主要用于安装完整的第三方软件：

```text
/opt/mihomo/
/opt/easytier/
/opt/myapp/
```

一个软件可以把自己的完整目录结构都放进去：

```text
/opt/myapp/
├── bin/
├── lib/
├── resources/
└── scripts/
```

因此 `/opt` 更适合：

- 一个软件包含很多文件；
- 软件自带完整目录结构；
- 解压后直接运行；
- 希望整个软件彼此隔离。

可以粗略理解为 Linux 里的 `C:\Program Files\`。如果软件只有一个独立二进制文件，`/usr/local/bin/` 通常比 `/opt` 更简洁。

## `/etc/`

主要存放系统和服务的配置文件：

```text
/etc/ssh/sshd_config
/etc/nginx/nginx.conf
/etc/mihomo/config.yaml
/etc/easytier/config.toml
```

自己部署服务时，通常为软件建立独立目录：

```text
/etc/mihomo/
/etc/easytier/
/etc/frp/
```

例如：

```text
/etc/mihomo/
└── config.yaml
```

```text
/etc
= 软件应该怎么运行
```

这里的配置通常就是管理员需要修改的内容。

## `/usr/lib/`

主要存放软件运行需要的动态库、内部组件、软件资源和软件包自带的 systemd unit：

```text
/usr/lib/systemd/system/docker.service
/usr/lib/systemd/system/sshd.service
```

以及大量 `*.so` 动态库文件。一般由系统和包管理器维护，不建议手动修改。

```text
/usr/lib
= 软件内部的零件仓库
```

## `/etc/systemd/system/`

这里主要放管理员自己创建或覆盖的 systemd 服务配置：

```text
/etc/systemd/system/mihomo.service
/etc/systemd/system/frps.service
/etc/systemd/system/easytier.service
```

假设 Mihomo 安装为：

```text
/usr/local/bin/mihomo
```

配置文件为：

```text
/etc/mihomo/config.yaml
```

则可以建立 `/etc/systemd/system/mihomo.service`，内容例如：

```ini
[Unit]
Description=Mihomo Service
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=/usr/local/bin/mihomo -d /etc/mihomo
Restart=on-failure
RestartSec=3

[Install]
WantedBy=multi-user.target
```

然后执行：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now mihomo
```

之后即可：

```bash
systemctl status mihomo

sudo systemctl restart mihomo
sudo systemctl stop mihomo

journalctl -u mihomo
journalctl -u mihomo -f
```

## `/usr/lib/systemd/system/` 与 `/etc/systemd/system/` 的区别

两个目录都可能出现 `.service` 文件，但用途不同：

```text
/usr/lib/systemd/system/
→ 软件包自己提供的 systemd 配置

/etc/systemd/system/
→ 管理员自己创建或修改的配置
```

通常 `/usr/lib/systemd/system/` 不要直接修改，因为软件更新后可能被覆盖；自己创建服务时应该使用 `/etc/systemd/system/`。

## 推荐的手动部署结构

对于 Mihomo、frp、EasyTier 这类小型单二进制程序，可以采用：

```text
/usr/local/bin/myapp
/etc/myapp/config.yaml
/etc/systemd/system/myapp.service
```

例如 Mihomo：

```text
/
├── usr/
│   └── local/
│       └── bin/
│           └── mihomo
│
├── etc/
│   ├── mihomo/
│   │   └── config.yaml
│   │
│   └── systemd/
│       └── system/
│           └── mihomo.service
```

整体逻辑：

```text
/usr/local/bin/
    ↓
程序本体

/etc/myapp/
    ↓
程序配置

/etc/systemd/system/
    ↓
程序如何作为服务运行
```

如果软件本身比较庞大，可以改成：

```text
/opt/myapp/
    ↓
完整软件目录

/etc/myapp/
    ↓
配置

/etc/systemd/system/myapp.service
    ↓
常驻服务
```

## 一句话记忆

```text
/usr/bin
→ 系统安装的软件

/usr/local/bin
→ 自己手动安装的小程序

/opt
→ 完整的第三方软件

/etc
→ 配置文件

/usr/lib
→ 软件内部依赖和组件

/etc/systemd/system
→ 自己写的常驻服务配置
```

```text
/usr/local/bin = 程序放哪里
/etc           = 程序怎么配置
systemd        = 程序怎么常驻运行
```

## 相关文章

- [Linux 手动安装软件的标准路径与安装流程](/blog/linux-manual-software-install-paths/)
- [Linux 上配置 EasyTier 并设置 systemd 常驻](/blog/linux-easytier-systemd/)
- [基于 frp 的内网穿透方法](/blog/frp-intranet-penetration/)
- [基于 EasyTier 的异地虚拟组网方法](/blog/easytier-virtual-network/)
