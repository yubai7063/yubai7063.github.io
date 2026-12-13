---
title: 终端美化方案：Ghostty + Zsh + Starship + Catppuccin
date: 2026-09-19
tags: [macOS, Linux, 终端, 开发环境]
description: 使用 Ghostty、Zsh、Oh My Zsh、Starship、Catppuccin 与 Maple Mono NF CN 搭建 macOS 和 Ubuntu 终端环境。
cover_ratio: 3/4
cover_color: rose
cover_quote: 终端、Shell、提示符、配色与字体分层解耦，一次搭好跨平台终端体验。
draft: false
---

个人使用的终端方案由以下几层组成：

| 层级         | 选择                                                             | 作用                       |
| ---------- | -------------------------------------------------------------- | ------------------------ |
| 终端 App     | [Ghostty](https://ghostty.org/)                                | 显示窗口、文字、颜色，管理标签页与分屏      |
| Shell      | [Zsh](https://www.zsh.org/)                                    | 解释并执行命令                  |
| Shell 配置框架 | [Oh My Zsh](https://ohmyz.sh/)                                 | 管理 Zsh 配置与插件             |
| 提示符        | [Starship](https://starship.rs/)                               | 展示目录、Git 状态、语言环境等信息      |
| 配色         | [Catppuccin](https://catppuccin.com/)                          | 统一终端和提示符的颜色              |
| 字体         | [Maple Mono NF CN](https://github.com/subframe7536/maple-font) | 提供等宽中英文、连字和 Nerd Font 图标 |

这几层彼此独立：Ghostty 不是 Shell，Oh My Zsh 的主题也不是终端配色。出现显示问题时，先判断问题属于字体、终端还是提示符，排查会容易很多。

本文主要面向 macOS，安装命令默认使用 [Homebrew](https://brew.sh/)；同时在存在平台差异的位置补充 Ubuntu 方法。macOS 如果尚未安装 Homebrew，应先完成安装，并确保 `brew --version` 能正常输出。Ubuntu 示例以当前仍受支持的版本为前提，并使用系统自带的 APT、Snap 或项目官方安装脚本。

## 字体：Maple Mono NF CN

通常使用 **Maple Mono NF CN**。名称中的含义如下：

- `NF`：加入 Nerd Font 图标，能够正确显示 Starship 的 Powerline 分隔符和各种工具图标；
- `CN`：内置中文、日文字形，中英文宽度保持适合终端的比例；
- 默认版本带连字，例如可以将 `->`、`!=` 等字符组合显示为连字。

### macOS

通过 Homebrew 安装：

```shell
brew install --cask font-maple-mono-nf-cn
```

### Ubuntu

打开 Maple Mono 的 [Releases](https://github.com/subframe7536/maple-font/releases/latest)，在 `NF-CN` 一行下载带连字的压缩包。高分辨率屏幕通常选择 `unhinted` 版本；低分辨率屏幕可以选择 hinted 版本。

先安装解压和字体缓存工具：

```shell
sudo apt update
sudo apt install unzip fontconfig
```

将下载的字体解压到当前用户的字体目录。下面以 `MapleMono-NF-CN-unhinted.zip` 为例；如果实际文件名不同，需要相应替换：

```shell
mkdir -p ~/.local/share/fonts/MapleMono
unzip ~/Downloads/MapleMono-NF-CN-unhinted.zip -d ~/.local/share/fonts/MapleMono
fc-cache -fv
```

确认 Fontconfig 能找到字体：

```shell
fc-match "Maple Mono NF CN"
```

安装完成后需要完全退出并重新打开 Ghostty。稍后可以使用 Ghostty 自带的字体列表检查字体是否被识别：

```shell
ghostty +list-fonts
```

如果不喜欢编程连字，可以改用 Maple Mono 项目提供的 `Normal` 或 `NL` 变体；但作为终端默认字体，`Maple Mono NF CN` 已经同时覆盖图标与中文，配置最简单。

## 终端 App：Ghostty

[Ghostty](https://ghostty.org/docs) 是使用原生界面和 GPU 加速的跨平台终端模拟器。在 macOS 上可以下载官方 `.dmg`，也可以通过 Homebrew 安装：

### macOS

```shell
brew install --cask ghostty
```

### Ubuntu

Ghostty 项目目前只直接发布 macOS 二进制；官方文档列出的 Ubuntu 二进制由社区维护。较简洁的方法是安装 Snap 包：

```shell
sudo snap install ghostty --classic
```

该 Snap 目前由外部维护者发布，但使用 Ghostty 自身的构建脚本，并纳入 Ghostty 的 CI。若不希望安装社区二进制，可以按照 [Ghostty 源码构建文档](https://ghostty.org/docs/install/build) 自行编译，不过步骤和依赖会明显更多。

Ghostty 本身不要求复杂配置。打开 Ghostty 后可以从菜单进入 `Settings` 打开配置文件；macOS 和 Ubuntu 也都支持跨平台的 XDG 路径：

```plain
~/.config/ghostty/config.ghostty
```

一个适合本方案的基础配置如下：

```ini
# 字体
font-family = Maple Mono NF CN
font-size = 15

# 跟随系统的浅色/深色外观
theme = dark:Catppuccin Mocha,light:Catppuccin Latte

# 轻微透明和模糊；如果更重视文字对比度，可以删除这两行
background-opacity = 0.95
background-blur = true

# 仅 macOS：让标题栏融入背景；Ubuntu 应删除这一行
macos-titlebar-style = transparent
```

保存后重新载入配置：macOS 使用 `Command + Shift + ,`，Ubuntu 使用 `Ctrl + Shift + ,`。部分设置只会影响新窗口；`background-opacity` 在 macOS 上需要完全重启 Ghostty，并且在原生全屏模式下不会生效。

Ghostty 内置大量主题，可以通过下面的命令查看准确名称：

```shell
ghostty +list-themes
```

如果 Ghostty 提示找不到字体，不要猜测字体名称，应从 `ghostty +list-fonts` 的输出中复制对应的 family name。

## Shell：Zsh + Oh My Zsh

### macOS

macOS 已经默认提供 Zsh。先检查当前环境：

```shell
zsh --version
echo "$SHELL"
```

第二条命令通常应输出 `/bin/zsh`。如果当前默认 Shell 不是 Zsh，可以执行：

```shell
chsh -s /bin/zsh
```

修改后需要退出 macOS 账户并重新登录，或者先执行 `exec zsh` 进入新的 Zsh 会话。

### Ubuntu

Ubuntu 通常默认使用 Bash，需要先从系统仓库安装 Zsh。Oh My Zsh 的安装还需要 `curl` 和 `git`：

```shell
sudo apt update
sudo apt install zsh curl git
```

将 Zsh 设置为当前用户的默认 Shell：

```shell
chsh -s "$(command -v zsh)"
```

退出 Ubuntu 桌面账户并重新登录后，再检查：

```shell
zsh --version
echo "$SHELL"
```

`echo "$SHELL"` 通常应输出 `/usr/bin/zsh`。如果暂时不想注销，也可以执行 `exec zsh` 进入新的 Zsh 会话。

### 安装 Oh My Zsh

Oh My Zsh 用于管理 `.zshrc`、插件和补全。官方安装命令为：

```shell
sh -c "$(curl -fsSL https://raw.githubusercontent.com/ohmyzsh/ohmyzsh/master/tools/install.sh)"
```

安装脚本会将已有的 `~/.zshrc` 重命名为 `~/.zshrc.pre-oh-my-zsh`。尽管如此，如果原配置中保存了重要的环境变量或路径，安装前仍建议手动备份：

```shell
cp ~/.zshrc ~/.zshrc.backup
```

如果 `raw.githubusercontent.com` 无法访问，可以使用 Oh My Zsh 官方镜像：

```shell
sh -c "$(curl -fsSL https://install.ohmyz.sh)"
```

### 配置 `.zshrc`

Starship 会接管提示符，因此不再启用 Oh My Zsh 自带主题。`~/.zshrc` 中与本方案直接相关的部分如下：

```zsh
export ZSH="$HOME/.oh-my-zsh"

# 提示符由 Starship 管理，避免与 Oh My Zsh 主题重复
ZSH_THEME=""

# 插件越多，Shell 启动通常越慢；只启用确实使用的插件
plugins=(git)

source "$ZSH/oh-my-zsh.sh"

# 放在 Oh My Zsh 初始化之后
eval "$(starship init zsh)"
```

保存后重新载入：

```shell
exec zsh
```

环境变量、Homebrew 初始化、语言版本管理器等原有配置仍可保留，不应为了套用示例而直接覆盖整个 `.zshrc`。

## Shell 提示符：Starship + Catppuccin

Starship 是跨 Shell 的提示符。它负责提示行的结构和内容，例如当前目录、Git 分支、命令执行时间，以及 Node.js、Python、Rust 等环境信息。

### 安装并启用 Starship

#### macOS

macOS 使用 Homebrew：

```shell
brew install starship
```

#### Ubuntu

Ubuntu 为兼容仍在使用的 LTS 版本，使用 Starship 官方安装脚本：

```shell
curl -sS https://starship.rs/install.sh | sh
```

该脚本默认将可执行文件安装到 `/usr/local/bin`，过程中可能要求输入 `sudo` 密码。Ubuntu 25.04 及以上也可以从 Ubuntu Universe 仓库安装，但为了让本文适用于更多 Ubuntu 版本，这里统一使用官方脚本。

确认 `~/.zshrc` 的末尾已经包含：

```zsh
eval "$(starship init zsh)"
```

执行 `exec zsh` 后，如果提示符发生变化，说明 Starship 已经生效。

### 使用 Catppuccin Powerline 预设

Starship 官方提供 [Catppuccin Powerline 预设](https://starship.rs/presets/catppuccin-powerline)。该预设依赖 Nerd Font 图标，这也是本方案使用 Maple Mono NF CN 的原因。

如果已有 `~/.config/starship.toml`，先备份：

```shell
mkdir -p ~/.config
cp ~/.config/starship.toml ~/.config/starship.toml.backup
```

如果文件尚不存在，`cp` 会提示找不到文件，可以忽略。然后生成官方预设：

```shell
starship preset catppuccin-powerline -o ~/.config/starship.toml
```

预设默认使用 `Catppuccin Mocha`。如果希望提示符随浅色界面调整，可以编辑 `~/.config/starship.toml` 中的 `palette`：

```toml
palette = "catppuccin_latte"
```

可用值包括：

- `catppuccin_mocha`
- `catppuccin_macchiato`
- `catppuccin_frappe`
- `catppuccin_latte`

Ghostty 的终端主题可以自动跟随系统明暗模式，但 Starship 配置文件中的 `palette` 是固定值，不会随系统外观自动切换。通常使用深色终端时保留默认的 `catppuccin_mocha` 即可。

## 完成后的配置关系

最终需要关注三个配置文件：

```plain
~/.config/ghostty/config.ghostty  # 字体、终端配色、窗口外观
~/.zshrc                         # Oh My Zsh 插件与 Starship 初始化
~/.config/starship.toml          # 提示符结构与 Catppuccin 配色
```

配置的加载顺序是：Ghostty 启动 Zsh → `.zshrc` 加载 Oh My Zsh → `.zshrc` 最后初始化 Starship → Starship 读取 `starship.toml`。

可以使用以下命令做一次整体检查：

```shell
echo "$SHELL"
zsh --version
starship --version
ghostty +list-fonts
exec zsh
```

正常情况下，应看到 Zsh 与 Starship 的版本信息、Maple Mono 相关字体，并在新 Shell 中显示 Catppuccin Powerline 提示符。

## 常见问题

### 图标显示为方框或乱码

通常是终端没有使用 Nerd Font。macOS 确认已经安装 `font-maple-mono-nf-cn`；Ubuntu 先运行 `fc-match "Maple Mono NF CN"`。然后运行 `ghostty +list-fonts`，将输出中的准确字体名填入 `font-family`，最后完全重启 Ghostty。

### Starship 没有出现

依次检查：

```shell
command -v starship
tail -n 10 ~/.zshrc
exec zsh
```

`command -v starship` 应返回可执行文件路径，`.zshrc` 末尾应有 `eval "$(starship init zsh)"`。

### 提示符出现两次或样式混杂

一般是 Oh My Zsh 主题与 Starship 同时修改提示符。将 `ZSH_THEME` 设为空，并确保 `.zshrc` 中只有一处 `starship init zsh`。

### Catppuccin 预设覆盖了原配置

`starship preset ... -o` 会写入目标文件。恢复备份：

```shell
cp ~/.config/starship.toml.backup ~/.config/starship.toml
exec zsh
```

### Zsh 启动变慢

先测量交互式 Shell 的启动时间：

```shell
time zsh -i -c exit
```

优先减少 `.zshrc` 中不使用的 Oh My Zsh 插件和重复初始化的工具。美化组件本身不宜堆叠：提示符保留 Starship 一个即可。

## Windows 平台局限

本方案以 macOS / Ubuntu 为主要目标，直接照搬到 Windows 会有以下限制：

| 层级 | 状态 | 说明 |
|------|------|------|
| 终端 App | ❌ | Ghostty 目前没有官方 Windows 二进制，配置语法（ini）也不通用 |
| Shell | ⚠️ | Windows 下通常用 Git Bash（Bash）或 WSL2，不是 Zsh；`chsh` 等 macOS/Linux 命令不适用 |
| Shell 框架 | ❌ | Oh My Zsh 强依赖 Zsh，在 Git Bash（Bash）下无法运行 |
| 提示符 | ✅ | Starship 跨 Shell，改用 `eval "$(starship init bash)"` 写入 `~/.bashrc` 即可 |
| 配色 | ✅ | Catppuccin Powerline 预设与终端无关，`starship.toml` 可直接复用 |
| 字体 | ✅ | Maple Mono NF CN 在 Windows 上手动安装即可 |

整体来看，**Starship + Catppuccin + 字体三层可以完整迁移**，但终端 App、Shell 和 Shell 框架三层需要替换：Ghostty 改用其他跨平台终端（如 WezTerm、Windows Terminal），Zsh + Oh My Zsh 改用 Git Bash 的 Bash 或 WSL2 中的 Zsh。若仅追求提示符美化，保留 Starship 一层已足够，无需引入 Shell 框架。

## 参考资料

- [Ghostty：安装](https://ghostty.org/docs/install/binary)
- [Ghostty：Linux 使用说明](https://ghostty.org/docs/linux)
- [Ghostty：配置文件](https://ghostty.org/docs/config)
- [Ghostty：字体配置](https://ghostty.org/docs/config/reference#font-family)
- [Ghostty：内置主题](https://ghostty.org/docs/features/theme)
- [Maple Mono：项目说明与安装](https://github.com/subframe7536/maple-font)
- [Ubuntu：Zsh 软件包](https://packages.ubuntu.com/search?keywords=zsh)
- [Oh My Zsh：安装说明](https://github.com/ohmyzsh/ohmyzsh#basic-installation)
- [Starship：安装与 Zsh 初始化](https://starship.rs/guide/)
- [Starship：Catppuccin Powerline 预设](https://starship.rs/presets/catppuccin-powerline)
