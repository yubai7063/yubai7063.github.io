---
title: Linux 服务器安装与配置 Clash 代理
date: 2026-09-19
tags: [Linux, 代理, Clash, 运维]
description: 在无 root 权限的 Linux 服务器上安装、配置与验证 Clash 代理，包括 Country.mmdb 准备、后台运行与默认代理组设置。
cover_ratio: 4/5
cover_color: sky
cover_quote: 无 sudo 权限也能跑通：~/.local/bin + ~/.config/clash 搞定 Linux 服务器代理。
draft: false
---

本文档用来记录使用 clash-verge-rev 进行网络代理的方法。

## 1. 安装 Clash 主程序

下载 clash linux 版本：

```shell
cd /tmp
wget https://github.com/WindSpiritSR/clash/releases/download/v1.18.0/clash-linux-amd64-v1.18.0.gz
gunzip clash-linux-amd64-v1.18.0.gz
chmod +x clash-linux-amd64-v1.18.0
```

没有 sudo 权限时候的安装路径：

```shell
mkdir -p ~/.local/bin
mv clash-linux-amd64-v1.18.0 ~/.local/bin/clash
chmod +x ~/.local/bin/clash
```

然后让服务器识别该命令：

```shell
echo 'export PATH=$HOME/.local/bin:$PATH' >> ~/.bashrc
source ~/.bashrc
```

最后验证安装：

```shell
clash -v
```

## 2. 配置文件与数据库

创建配置目录：

```shell
mkdir -p ~/.config/clash
cd ~/.config/clash
```

然后将本地 clash 配置的 .yaml 文件复制为 `config.yaml`并保存到 `~/.config/clash`路径下。

下载地理数据库文件：

```shell
wget -O Country.mmdb https://github.com/Dreamacro/maxmind-geoip/releases/latest/download/Country.mmdb
```

（下载不成功的话也可以本地下载好，重命名文件名为 `Country.mmdb`之后保存到对应路径）

检查文件完整性，确认包含有 `config.yaml` 和 `Country.mmdb`：

```shell
ls -lh ~/.config/clash
```

## 3. 启动 Clash

前台运行 clash：

```shell
clash -d ~/.config/clash
```

正常输出如下：

```shell
inbound http://:7890 created successfully
inbound socks://:7891 created successfully
inbound mixed://:7894 created successfully
```

（在没有管理员权限的情况下，可能有两个端口无法启动，只要上述的三个可以正常工作即可。）

忽略非 root 错误 -> 若出现：

```shell
create addr :7892 udp listener error: operation not permitted
```

属于 `redir-port` 和 `tproxy-port` 权限限制，无需处理，可安全忽略。

可以使用 nohup 或者 tmux 后台运行 clash。

## 4. 验证代理是否生效

```shell
curl -x http://127.0.0.1:7890 https://www.google.com -I
```

若返回 http2/200，则说明代理生效。

## 5. 配置默认代理组

首先确保 `config.yaml`中有代理组 `proxy-groups`配置，然后设置默认规则，在 rules 列表结尾添加`match <group_name>`，其中 `<group_name>`部分填写对应的代理组的组名。

这样所有未匹配的流量都会走 `group_name`。

最后重启 clash：

```shell
pkill clash
clash -d ~/.config/clash
```

## 6. 检查当前代理组状态

```shell
curl http://127.0.0.1:9090/proxies | jq '.proxies["⚓️ 节点选择"]'
```

若输出结果中包含类似 `"now": "♻️ 自动选择（普通节点）"`，则说明默认代理组启用成功。
