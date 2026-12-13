---
title: Linux 手动安装软件的标准路径、目录约定与部署模板
date: 2026-09-25
tags: [Linux, 运维, systemd, 开发环境]
description: 合并整理 Linux 常用目录约定、手动安装软件的标准路径与流程，以及常驻服务的权限分工、安装脚本骨架、加固 systemd 模板与验收清单。
cover_ratio: 3/4
cover_color: apricot
cover_quote: /opt 放本体，/usr/local/bin 放入口，/etc 放配置，/var 放数据，/etc/systemd/system 管常驻。
draft: false
---

本文用于规范 Ubuntu / Debian 等 Linux 系统中，通过**二进制文件、压缩包、安装包、GitHub Release、源码仓库**等方式手动安装软件时的目录结构和操作流程。

目标是做到：

- 软件本体、配置、数据彼此分离；
- 不污染系统包管理器管理的目录；
- 软件方便升级、卸载和迁移；
- systemd 服务结构统一；
- 不同软件使用相同的安装习惯；
- 后续可以方便地固化为 Agent Skill 或自动安装脚本。

## 1. 总体目录规范

推荐遵循 Linux FHS 的基本思想，并额外遵循一条规则：

> **说明**：系统包管理器管理 `/usr`，管理员手动安装的软件优先使用 `/usr/local` 和 `/opt`。

常用目录：

| 目录                     | 用途                | 示例                         |
| ---------------------- | ----------------- | -------------------------- |
| `/usr/local/bin/`      | 手动安装的可执行命令        | `mihomo`、`easytier-cli`    |
| `/usr/local/sbin/`     | 管理员使用的系统管理命令      | 自定义 daemon 管理工具            |
| `/opt/<app>/`          | 完整第三方软件目录         | `/opt/mihomo/`             |
| `/etc/<app>/`          | 系统级配置文件           | `/etc/mihomo/config.yaml`  |
| `/var/lib/<app>/`      | 程序持久化运行数据         | 数据库、状态数据                   |
| `/var/log/<app>/`      | 日志                | `/var/log/mihomo/`         |
| `/var/cache/<app>/`    | 可重新生成的缓存          | GeoIP 缓存等                  |
| `/run/<app>/`          | 临时运行状态            | PID、socket                 |
| `/usr/local/src/`      | 手动下载、编译的源码        | `/usr/local/src/easytier/` |
| `/etc/systemd/system/` | 管理员创建的 systemd 服务 | `mihomo.service`           |

用户级软件则对应：

```text
~/.local/bin/
~/.local/share/
~/.config/
~/.cache/
~/.local/state/
```

## 2. 最重要的路径选择原则

可以简单记成：

```text
命令                 → /usr/local/bin/
完整程序             → /opt/<app>/
配置                 → /etc/<app>/
运行数据             → /var/lib/<app>/
日志                 → /var/log/<app>/
缓存                 → /var/cache/<app>/
源码                 → /usr/local/src/<app>/
systemd 服务         → /etc/systemd/system/
```

例如安装 Mihomo：

```text
/opt/mihomo/
├── mihomo
└── ...

/etc/mihomo/
└── config.yaml

/var/lib/mihomo/

/var/log/mihomo/

/usr/local/bin/mihomo
    ↓
/opt/mihomo/mihomo

/etc/systemd/system/mihomo.service
```

其中 `/usr/local/bin/mihomo` 通常只是一个软链接：

```bash
sudo ln -s /opt/mihomo/mihomo /usr/local/bin/mihomo
```

这样就可以直接 `mihomo -v`，而无需输入 `/opt/mihomo/mihomo -v`。

## 3. 为什么不推荐直接使用 `/usr/bin`

不要把手动安装的软件随意放进：

```text
/usr/bin
/usr/sbin
/usr/lib
```

这些目录通常由 `apt`、`dpkg`、`rpm`、`dnf` 等系统包管理器维护，例如 `/usr/bin/curl`、`/usr/bin/git`、`/usr/bin/python3` 通常都是系统软件包安装的。

管理员手动安装的软件应该优先使用：

```text
/usr/local/bin
/usr/local/lib
/usr/local/share
```

这样可以避免和系统软件包发生冲突。同理，`/usr/lib/`（存放软件动态库 `*.so` 与软件包自带的 `/usr/lib/systemd/system/`）由系统与包管理器维护，也不应手动改动。

用一句话区分系统目录与管理员手动目录：

```text
/usr/bin              → 系统包管理器安装的命令
/usr/local/bin        → 管理员自己手动安装的命令
/usr/lib              → 系统软件内部零件库（含包管理器自带的 systemd unit）
/opt                  → 完整的第三方软件（类似 Program Files）
/etc                  → 程序配置文件
/etc/systemd/system   → 管理员自己编写的常驻服务配置
```

## 4. `/usr/local/bin` 和 `/opt` 如何选择

这是手动安装软件时最重要的判断之一。

### 情况 A：只有一个独立二进制文件

例如 Release 下载得到 `easytier-core`，并且它本身就是完整程序，不需要额外资源，可以直接：

```bash
sudo install -m 755 easytier-core /usr/local/bin/easytier-core
```

最终：

```text
/usr/local/bin/easytier-core
```

这是最简单的情况，适用于：

- 单文件 CLI；
- Go 编译程序；
- Rust 编译程序；
- 静态链接二进制；
- 简单 daemon。

## 5. 情况 B：软件包含多个文件

例如：

```text
mihomo/
├── mihomo
├── Country.mmdb
├── geoip.dat
└── resources/
```

这种情况下不要把所有东西全部塞进 `/usr/local/bin/`，应该安装到 `/opt/mihomo/`：

```bash
sudo mkdir -p /opt/mihomo
sudo cp -a mihomo/* /opt/mihomo/
sudo ln -s /opt/mihomo/mihomo /usr/local/bin/mihomo
```

形成：

```text
/opt/mihomo/
├── mihomo
├── Country.mmdb
├── geoip.dat
└── resources/

/usr/local/bin/mihomo
    -> /opt/mihomo/mihomo
```

这种方式尤其适合：

- GitHub Release；
- 解压即用的软件；
- 官方提供的 tar.gz；
- 包含资源文件的软件；
- 版本需要独立管理的软件。

## 6. 推荐使用版本目录

对于经常升级的软件，可以进一步使用 `/opt/<app>/<version>/`：

```text
/opt/easytier/
├── 2.4.5/
│   ├── easytier-core
│   └── easytier-cli
└── current -> 2.4.5
```

然后：

```text
/usr/local/bin/easytier-core
    -> /opt/easytier/current/easytier-core
```

升级到 `2.5.0` 时：

```text
/opt/easytier/
├── 2.4.5/
├── 2.5.0/
└── current -> 2.5.0
```

只需要修改 `current` 软链接即可。这样可以非常方便地：

- 升级；
- 回滚；
- 保留旧版本；
- 自动化部署。

## 7. 下载的压缩包放在哪里

安装包例如 `mihomo-linux-amd64.tar.gz`、`easytier-linux-x86_64.zip`、`app.deb` 只是安装介质，不是软件本身。

临时安装可以下载到 `/tmp/` 或 `~/Downloads/`：

```bash
cd /tmp
wget <URL>
```

安装完成以后即可删除。不要长期把 `*.tar.gz`、`*.zip`、`*.deb` 放在 `/opt/`，除非有特殊的离线备份需求。

## 8. GitHub Release 二进制安装标准流程

假设下载 `example-linux-amd64.tar.gz`，推荐流程如下。

### ① 创建临时目录

```bash
cd /tmp
mkdir example-install
cd example-install
```

### ② 下载 Release

```bash
wget <release-url>
```

或者：

```bash
curl -LO <release-url>
```

### ③ 解压

```bash
tar -xzf example-linux-amd64.tar.gz
```

或：

```bash
unzip example-linux-amd64.zip
```

### ④ 检查内容

```bash
ls -lah
```

判断它属于单文件程序还是完整程序目录。

### ⑤ 单文件程序

如果只有 `example`：

```bash
sudo install -m 755 example /usr/local/bin/example
```

### ⑥ 多文件程序

如果是：

```text
example/
├── example
├── lib/
├── assets/
└── ...
```

则：

```bash
sudo mkdir -p /opt/example
sudo cp -a example/. /opt/example/
sudo ln -s /opt/example/example /usr/local/bin/example
```

### ⑦ 验证

```bash
which example
```

应该得到 `/usr/local/bin/example`，然后：

```bash
example --version
```

## 9. `.deb` 安装包

如果官方提供 `example.deb`，优先直接让系统包管理器安装：

```bash
sudo apt install ./example.deb
```

或者：

```bash
sudo dpkg -i example.deb
```

如果存在依赖问题：

```bash
sudo apt -f install
```

更推荐 `sudo apt install ./example.deb`，因为 apt 会自动处理依赖。这种情况下：

> **提示**：不需要自己决定 `/opt`、`/usr/local/bin` 等位置，软件包自身会定义安装路径。

可以查看它安装了哪些文件：

```bash
dpkg -L example
```

## 10. `.rpm` 安装包

在 Fedora / Rocky / RHEL 等系统中：

```bash
sudo dnf install ./example.rpm
```

旧系统也可能使用：

```bash
sudo rpm -i example.rpm
```

同样：如果存在官方 rpm/deb，通常优先使用软件包，而不是手动拆文件。

## 11. `.tar.gz` 不一定等于“安装包”

需要区分两种 tar.gz。

第一种，`example-linux-amd64.tar.gz` 里面已经有 `example`，这是**预编译二进制 Release**，解压后直接安装。

第二种，`example-source.tar.gz` 里面是 `src/`、`Makefile`、`configure`、`CMakeLists.txt`、`Cargo.toml`、`go.mod`，这是**源码**，需要编译。

所以解压以后第一件事通常应该是 `ls`，查看目录结构。

## 12. GitHub 开源项目源码安装

如果需要 `git clone`，源码推荐放在 `/usr/local/src/`：

```bash
cd /usr/local/src
sudo git clone https://github.com/example/example.git
```

最终得到 `/usr/local/src/example/`。

不过开发、修改源码时，更推荐放到普通用户目录，例如 `~/src/example` 或 `~/Projects/example`，原因是普通用户操作更方便。因此可以区分：

```text
只是为了编译安装：
    /usr/local/src/

需要自己开发：
    ~/Projects/
```

## 13. C / C++ 项目

传统项目可能使用：

```bash
./configure
make
sudo make install
```

默认通常安装到 `/usr/local/`，例如 `/usr/local/bin/`、`/usr/local/lib/`、`/usr/local/include/`、`/usr/local/share/`，这是合理的。如果可以指定 PREFIX：

```bash
./configure --prefix=/usr/local
make
sudo make install
```

CMake 项目通常：

```bash
cmake -S . -B build \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX=/usr/local

cmake --build build

sudo cmake --install build
```

## 14. Go 项目

如果只是自己编译：

```bash
git clone <repo>
cd <repo>

go build
```

得到 `example` 后：

```bash
sudo install -m 755 example /usr/local/bin/example
```

如果程序还有 `assets`、`templates`、`web` 等资源，则推荐安装到 `/opt/example/`，再创建 `/usr/local/bin/example` 软链接。

## 15. Rust 项目

通常：

```bash
cargo build --release
```

最终产物在 `target/release/example`：

```bash
sudo install -m 755 \
  target/release/example \
  /usr/local/bin/example
```

如果应用包含多个组件，同样使用 `/opt/example/`。

## 16. Node.js 开源项目

Node 项目通常不能简单地只复制 `index.js`，因为还存在 `package.json`、`node_modules`、`dist` 与配置。服务器部署推荐：

```text
/opt/example/
├── package.json
├── pnpm-lock.yaml
├── dist/
└── node_modules/
```

启动：

```bash
node /opt/example/dist/index.js
```

systemd：

```ini
ExecStart=/usr/bin/node /opt/example/dist/index.js
```

如果项目提供全局 CLI，则也可能使用 `npm install -g`，这种情况下交给 npm 管理。

## 17. Python 项目

不推荐 `sudo pip install ...` 直接污染系统 Python。服务器应用推荐：

```text
/opt/example/
├── .venv/
├── src/
└── ...
```

例如：

```bash
sudo mkdir -p /opt/example
sudo chown $USER:$USER /opt/example

cd /opt/example

python3 -m venv .venv
source .venv/bin/activate

pip install ...
```

systemd 中使用：

```ini
ExecStart=/opt/example/.venv/bin/python /opt/example/main.py
```

## 18. 配置文件统一放 `/etc`

例如：

```text
/etc/mihomo/config.yaml
/etc/easytier/config.toml
/etc/frp/frps.toml
/etc/frp/frpc.toml
```

不要把长期运行的服务器配置散落在 `/root/`、`~/Downloads/`、项目源码目录或 `/tmp/`。标准结构是 `/etc/<app>/`：

```bash
sudo mkdir -p /etc/mihomo
sudo nano /etc/mihomo/config.yaml
```

## 19. 为什么配置和程序要分离

不要把 `/opt/mihomo/config.yaml` 作为默认方案，更推荐：

```text
程序：
/opt/mihomo/

配置：
/etc/mihomo/

数据：
/var/lib/mihomo/
```

这样升级时即使 `rm -rf /opt/mihomo`，也不会删除配置。例如：

```text
旧：
/opt/mihomo/1.19/

新：
/opt/mihomo/1.20/

配置始终：
/etc/mihomo/config.yaml
```

升级非常简单。

## 20. 持久化数据放 `/var/lib`

程序产生的重要运行数据，例如数据库、状态文件、节点数据、索引、内部持久化信息，应该放 `/var/lib/<app>/`：

```text
/var/lib/example/
```

和配置文件不同：

```text
/etc/example/
    = 管理员提供给程序的配置

/var/lib/example/
    = 程序自己产生并维护的数据
```

## 21. 日志放 `/var/log`

传统日志文件放在 `/var/log/<app>/`，例如 `/var/log/mihomo/mihomo.log`。不过使用 systemd 时，更推荐直接输出到 `stdout` / `stderr`，让 `journald` 统一管理：

```bash
journalctl -u mihomo
```

实时查看：

```bash
journalctl -u mihomo -f
```

因此很多现代服务不需要自己创建 `/var/log/mihomo/`。

## 22. systemd 服务应该放在哪里

这是一个非常容易混淆的地方。软件包安装的 systemd 服务可能位于 `/usr/lib/systemd/system/`，或者某些发行版的 `/lib/systemd/system/`。

> **注意**：管理员自己创建的服务应该放 `/etc/systemd/system/`，不要手动修改 `/usr/lib/systemd/system/` 里面的软件包文件。

例如：

```text
/etc/systemd/system/mihomo.service
```

## 23. systemd 服务模板

例如程序 `/opt/example/example`、配置 `/etc/example/config.yaml`，创建 `/etc/systemd/system/example.service`：

```bash
sudo nano /etc/systemd/system/example.service
```

内容：

```ini
[Unit]
Description=Example Service
After=network-online.target
Wants=network-online.target

[Service]
Type=simple

ExecStart=/opt/example/example \
    -c /etc/example/config.yaml

Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```

加载、启动与开机自启：

```bash
sudo systemctl daemon-reload
sudo systemctl start example
sudo systemctl enable example
```

或者一次性：

```bash
sudo systemctl enable --now example
```

查看状态与日志：

```bash
systemctl status example

journalctl -u example -f
```

长期运行的服务还可以加入一组最小加固项：`WorkingDirectory`、`UMask=0077`、`NoNewPrivileges=true`、`PrivateTmp=true`、`ProtectSystem=strict`、`ProtectHome=true`、`ReadWritePaths=/var/lib/<app>`，以及用 `RuntimeDirectory=<app>` 自动创建 `/run/<app>/`。其中 `ProtectSystem=strict` 会把整个文件系统挂为只读，必须同时用 `ReadWritePaths` 放开程序真正需要写入的目录，否则服务会以权限错误反复重启。

## 24. 建议创建独立系统用户

长期运行的 daemon 不推荐直接使用 `root`，可以：

```bash
sudo useradd \
  --system \
  --no-create-home \
  --shell /usr/sbin/nologin \
  example
```

然后：

```bash
sudo mkdir -p /var/lib/example
sudo chown -R example:example /var/lib/example
```

systemd：

```ini
[Service]

User=example
Group=example

ExecStart=/opt/example/example \
    -c /etc/example/config.yaml
```

这样即使程序存在漏洞，也不会直接获得 root 权限。配置目录也需要相应授权：如果配置含密钥而收紧到 `0600`，应把 `/etc/<app>/` 改为服务账号所有并保持 `0700`，例如 `sudo chown -R example:example /etc/example && sudo chmod 700 /etc/example`；否则服务会以“配置文件不可读”启动失败。

## 25. 标准服务器软件目录结构

一个比较完整的软件可以采用：

```text
/opt/example/
├── 1.0.0/
│   ├── bin/
│   ├── lib/
│   └── resources/
│
└── current -> 1.0.0

/etc/example/
└── config.yaml

/var/lib/example/

/var/cache/example/

/usr/local/bin/example
    -> /opt/example/current/bin/example

/etc/systemd/system/example.service
```

运行关系：

```text
systemd
   │
   ▼
/usr/local/bin/example
   │
   ▼
/opt/example/current/bin/example
   │
   ├── config → /etc/example/config.yaml
   │
   └── data   → /var/lib/example/
```

这是一种非常适合长期服务器维护的结构。

## 26. 简单软件不需要过度设计

如果一个软件真的只有一个 10 MB 的静态二进制文件，那么 `/usr/local/bin/example` 完全足够，没必要创建 `/opt/example/`。所以判断原则是：

```text
单个独立二进制
        ↓
/usr/local/bin


多个程序/资源/库
        ↓
/opt/<app>
        +
/usr/local/bin/<command> → 软链接
```

## 27. 用户级安装

如果软件只有自己使用、不需要 root、不作为系统服务，可以完全不使用 `/opt`。例如：

```text
~/.local/bin/example
```

确保 `~/.local/bin` 存在于 `$PATH`：

```bash
echo $PATH
```

用户配置、数据与缓存分别是：

```text
~/.config/example/config.yaml

~/.local/share/example/

~/.cache/example/
```

形成：

```text
~/.local/bin/example

~/.config/example/config.yaml

~/.local/share/example/

~/.cache/example/
```

## 28. 软件升级标准流程

假设 `/opt/example/1.0.0` 升级到 `1.1.0`，下载 `/tmp/example-1.1.0.tar.gz`，解压并安装到 `/opt/example/1.1.0/`，然后：

```bash
sudo ln -sfn \
  /opt/example/1.1.0 \
  /opt/example/current
```

重启与验证：

```bash
sudo systemctl restart example

example --version
```

如果出现问题，只需要：

```bash
sudo ln -sfn \
  /opt/example/1.0.0 \
  /opt/example/current

sudo systemctl restart example
```

即可回滚。

## 29. 软件卸载标准流程

手动安装的软件通常不存在 `apt remove`，所以良好的目录结构尤其重要。

如果软件采用 `/opt/example/`、`/etc/example/`、`/var/lib/example/`、`/usr/local/bin/example`、`/etc/systemd/system/example.service` 的布局，卸载顺序是：

```bash
sudo systemctl disable --now example
```

删除 systemd：

```bash
sudo rm /etc/systemd/system/example.service
sudo systemctl daemon-reload
```

删除程序与命令：

```bash
sudo rm -rf /opt/example
sudo rm /usr/local/bin/example
```

如果确认不再保留配置与数据：

```bash
sudo rm -rf /etc/example
sudo rm -rf /var/lib/example
```

这样不会留下大量未知文件。

## 30. 各种安装来源的推荐方式

| 软件形式 | 推荐安装方式 |
| --- | --- |
| apt 官方仓库 | `apt install` |
| 官方 `.deb` | `apt install ./xxx.deb` |
| 官方 `.rpm` | `dnf install ./xxx.rpm` |
| 单个静态二进制 | `/usr/local/bin` |
| 多文件 Release | `/opt/<app>` + `/usr/local/bin` 软链接 |
| GitHub Release | `/opt` 或 `/usr/local/bin` |
| C/C++ 源码 | `/usr/local/src` → `/usr/local` |
| Go/Rust 单文件编译结果 | `/usr/local/bin` |
| Node 服务项目 | `/opt/<app>` |
| Python 服务项目 | `/opt/<app>` + venv |
| 自定义配置 | `/etc/<app>` |
| systemd 服务 | `/etc/systemd/system` |

## 31. 推荐的优先级

安装一个 Linux 软件时，可以按照下面顺序判断：

```text
① 官方 apt / dnf 仓库？
        │
        └─ 是 → 使用包管理器
        │
        ▼
② 官方 .deb / .rpm？
        │
        └─ 是 → 使用 apt / dnf 安装
        │
        ▼
③ 官方预编译 Release？
        │
        ├─ 单文件 → /usr/local/bin
        │
        └─ 多文件 → /opt/<app>
        │
        ▼
④ 只有源码？
        │
        └─ 编译 → 安装到 /usr/local 或 /opt
```

通常的优先级是：

> **提示**：官方软件包 > 官方预编译二进制 > 自己编译源码。没有必要时，不优先选择源码编译。

## 32. 推荐的统一安装模板

对于以后安装的大多数 GitHub 服务型程序，可以统一采用：

```text
# 程序
/opt/<app>/

# CLI 入口
/usr/local/bin/<app>
    -> /opt/<app>/<app>

# 配置
/etc/<app>/

# 数据
/var/lib/<app>/

# systemd
/etc/systemd/system/<app>.service
```

如果需要版本管理：

```text
/opt/<app>/
├── 1.0.0/
├── 1.1.0/
└── current -> 1.1.0

/usr/local/bin/<app>
    -> /opt/<app>/current/<app>
```

这是比较推荐的服务器部署模式。

## 33. 一个完整示例

假设安装 `myapp-linux-amd64.tar.gz`。解压与安装：

```bash
cd /tmp

tar -xzf myapp-linux-amd64.tar.gz

sudo mkdir -p /opt/myapp/1.0.0

sudo cp -a myapp/. \
  /opt/myapp/1.0.0/
```

建立版本链接与命令：

```bash
sudo ln -s \
  /opt/myapp/1.0.0 \
  /opt/myapp/current

sudo ln -s \
  /opt/myapp/current/myapp \
  /usr/local/bin/myapp
```

建立配置与数据目录：

```bash
sudo mkdir -p /etc/myapp
sudo nano /etc/myapp/config.yaml

sudo mkdir -p /var/lib/myapp
```

建立 systemd：

```bash
sudo nano /etc/systemd/system/myapp.service
```

```ini
[Unit]
Description=MyApp
After=network-online.target
Wants=network-online.target

[Service]
Type=simple

ExecStart=/usr/local/bin/myapp \
    -c /etc/myapp/config.yaml

Restart=on-failure
RestartSec=5

[Install]
WantedBy=multi-user.target
```

加载、启动与检查：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now myapp

systemctl status myapp

journalctl -u myapp -f
```

最终结构：

```text
/
├── opt/
│   └── myapp/
│       ├── 1.0.0/
│       │   └── myapp
│       └── current -> 1.0.0
│
├── usr/
│   └── local/
│       └── bin/
│           └── myapp
│               -> /opt/myapp/current/myapp
│
├── etc/
│   ├── myapp/
│   │   └── config.yaml
│   │
│   └── systemd/
│       └── system/
│           └── myapp.service
│
└── var/
    └── lib/
        └── myapp/
```

## 34. 属主、权限分工与生产级安装模板

将上面的目录规范落到可复用的常驻服务部署上，推荐按如下属主与权限分工（`<app>` 为小写程序名，同时作为目录名与默认服务账号；`<command>` 为命令名，通常与 `<app>` 相同）：

| 路径 | 内容 | 属主 | 权限 |
| --- | --- | --- | --- |
| `/opt/<app>/<version>/` | 程序本体（解压后的原样） | `root:root` | `0755` |
| `/opt/<app>/current` | 指向当前版本的软链接 | `root:root` | 符号链接 |
| `/usr/local/bin/<command>` | 命令入口，指向 `/opt/<app>/current/<command>` | `root:root` | 符号链接 |
| `/etc/<app>/` | 配置目录 | `<user>:<user>` | `0700` |
| `/etc/<app>/config.yaml` | 含密钥的配置 | `<user>:<user>` | `0600` |
| `/var/lib/<app>/` | 程序自己维护的持久数据 | `<user>:<user>` | `0700` |
| `/var/cache/<app>/` | 可重建缓存（可选） | `<user>:<user>` | `0755` |
| `/var/backups/<app>/<时间戳>/` | 覆盖前备份与回滚脚本 | `root:root` | `0700` |
| `/etc/systemd/system/<app>.service` | 管理员单元 | `root:root` | `0644` |

核心约束：

- **只保留一份程序本体**：不在 `/usr/bin`、家目录或 `/opt` 之外再放第二份二进制；`readlink -f /usr/local/bin/<command>` 必须指向 `/opt/<app>/current/<command>`。
- **配置含密钥时收紧权限**：目录 `0700` + 文件 `0600`，属主为服务账号；若程序把配置目录当作工作目录（如 `-d /etc/<app>`），要么整体授权给服务账号，要么显式拆分为 `-d /var/lib/<app> -f /etc/<app>/config.yaml`。
- **覆盖前先备份**：覆盖任何既有安装前，把配置、数据与旧单元备份到 `/var/backups/<app>/$(date +%Y%m%d-%H%M%S)/`（`0700`）。

### 可复用安装脚本骨架

```bash
#!/usr/bin/env bash
set -euo pipefail

APP="example"          # 程序名：目录名与服务账号
CMD="example"          # 命令名，通常等于 APP
VERSION="1.0.0"        # 升级时只改这里，再重跑本段
OWNER="<owner>"        # GitHub 组织名
ARCH="$(uname -m)"; case "$ARCH" in
  x86_64|amd64)  ARCH=amd64 ;;
  aarch64|arm64) ARCH=arm64 ;;
  *) echo "unsupported arch: $ARCH" >&2; exit 1 ;;
esac

WORK="${WORK:-$HOME/workspace}"; mkdir -p "$WORK"
URL="https://github.com/$OWNER/$APP/releases/download/v$VERSION/$APP-linux-$ARCH-v$VERSION.tar.gz"
PKG="$WORK/$APP-linux-$ARCH-v$VERSION.tar.gz"

# 1. 前置检查
command -v curl tar systemctl >/dev/null
[ "$(id -u)" -eq 0 ] || { echo "run with sudo" >&2; exit 1; }

# 2. 下载并校验完整性
curl --fail --location --show-error --retry 3 --retry-delay 2 "$URL" -o "$PKG"
test -s "$PKG"
if curl -fsSL "$URL.sha256" -o "$PKG.sha256"; then
  (cd "$WORK" && sha256sum -c "$PKG.sha256")
else
  echo "release publishes no checksum: verify manually before installing" >&2
  exit 1
fi

# 3. 解压到临时目录并确认结构
TMP="$(mktemp -d "$WORK/$APP-install.XXXXXX")"
tar -xzf "$PKG" -C "$TMP"
find "$TMP" -maxdepth 2 -type f -print

# 4. 程序本体：版本目录 + current 软链接
install -d -o root -g root -m 0755 "/opt/$APP/$VERSION"
cp -a "$TMP/$APP/." "/opt/$APP/$VERSION/"
ln -sfn "/opt/$APP/$VERSION" "/opt/$APP/current"

# 5. 命令入口
ln -sfn "/opt/$APP/current/$CMD" "/usr/local/bin/$CMD"

# 6. 服务账号
id -u "$APP" >/dev/null 2>&1 \
  || useradd --system --no-create-home --shell /usr/sbin/nologin "$APP"

# 7. 配置与数据目录
install -d -o "$APP" -g "$APP" -m 0700 "/etc/$APP"
install -d -o "$APP" -g "$APP" -m 0700 "/var/lib/$APP"

# 8. 注册并启动 systemd 单元
install -m 0644 "./$APP.service" "/etc/systemd/system/$APP.service"
systemctl daemon-reload
systemctl enable --now "$APP.service"

# 9. 验证并清理临时目录
readlink -f "/usr/local/bin/$CMD"
"/usr/local/bin/$CMD" --version
systemctl is-active "$APP.service"
journalctl -u "$APP.service" -n 30 --no-pager
rm -rf "$TMP"
```

### 加固的 systemd 单元模板

```ini
[Unit]
Description=<app> service
Wants=network-online.target
After=network-online.target

[Service]
Type=simple
User=<user>
Group=<user>
WorkingDirectory=/opt/<app>/current
ExecStart=/usr/local/bin/<command> -c /etc/<app>/config.yaml
Restart=on-failure
RestartSec=5
UMask=0077
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/<app>
RuntimeDirectory=<app>
# 仅在确实需要特权能力时按需放开：
# AmbientCapabilities=CAP_NET_ADMIN CAP_NET_BIND_SERVICE

[Install]
WantedBy=multi-user.target
```

- `ExecStart` 指向 `/usr/local/bin/<command>` 软链接，而非具体的 `/opt/<app>/<version>/`，避免升级后单元失效。
- 需要独立文件日志而非 journald 时，可加 `LogsDirectory=<app>`，由 systemd 自动管理 `/var/log/<app>/`。
- 需要特权能力时优先用 `AmbientCapabilities` 最小授权，而非直接去掉 `User=` 以 root 运行。

### 部署验收清单

- [ ] `readlink -f /usr/local/bin/<command>` 指向 `/opt/<app>/current/<command>`，全机无多余副本；
- [ ] `<command> --version` 与目标版本一致；
- [ ] `systemctl is-enabled <app>.service` 为 `enabled`，`systemctl is-active` 为 `active`；
- [ ] `systemctl show -p FragmentPath <app>.service` 确认生效路径位于 `/etc/systemd/system/`；
- [ ] 以服务账号验证配置可读（支持校验子命令时执行 `sudo -u <user> /usr/local/bin/<command> -t -c /etc/<app>/config.yaml`）；
- [ ] `stat -c '%U:%G %a' /etc/<app> /var/lib/<app>` 与权限表一致；
- [ ] `journalctl -u <app>.service -n 50 --no-pager` 无 `permission denied`、`address already in use` 或反复重启；
- [ ] `ss -ltnp` 确认监听端口符合预期，未意外暴露管理端口到 `0.0.0.0`；
- [ ] 临时解压目录已清理，备份保留在 `/var/backups/<app>/`。

## 35. 最终速查表

记不住所有 Linux 目录时，只需要记住下面这几条：

```text
安装软件：

单文件：
/usr/local/bin/<app>

完整第三方软件：
/opt/<app>

源码：
/usr/local/src/<app>


配置：

/etc/<app>


数据：

/var/lib/<app>


日志：

journalctl

或：

/var/log/<app>


systemd：

/etc/systemd/system/<app>.service
```

一句话总结：

> **提示**：`/opt` 放软件本体，`/usr/local/bin` 提供命令入口，`/etc` 放配置，`/var` 放运行数据，`/etc/systemd/system` 管理常驻服务。

对于以后手动部署的 Mihomo、EasyTier、FRP、自建 Bot、Agent 服务等程序，都可以优先套用这一套目录规范。

## 相关文章

- [Linux 上配置 EasyTier 并设置 systemd 常驻](/blog/linux-easytier-systemd/)
- [基于 EasyTier 的异地虚拟组网方法](/blog/easytier-virtual-network/)
- [基于 frp 的内网穿透方法](/blog/frp-intranet-penetration/)
