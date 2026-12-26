---
title: Ubuntu / Debian 安装与配置 Nginx 速通
date: 2026-12-26
tags: [Nginx, Linux, 运维]
description: 在 Ubuntu / Debian 服务器上快速安装 Nginx、配置 UFW 防火墙放行规则以及常用 systemctl 运维命令速查。
cover_color: sage
cover_quote: apt 安装、ufw 放行、systemctl 运维，五分钟把 Nginx 跑起来。
draft: false
---

## 1. 更新软件包并安装 Nginx

```shell
sudo apt update
sudo apt install nginx -y
```

## 2. 验证运行状态

```shell
sudo systemctl status nginx
```

看到 `active (running)` 字样即表示 Nginx 已正常启动。

## 3. 配置防火墙（UFW）

```shell
# 允许 HTTP 流量
sudo ufw allow 'Nginx HTTP'

# 如需 HTTPS，同时允许 HTTPS 流量
sudo ufw allow 'Nginx HTTPS'
```

可通过 `sudo ufw status` 确认规则已生效。

## 4. 访问测试

在浏览器中访问服务器 IP（本机环境访问 `127.0.0.1` 或 `localhost`），看到 **"Welcome to nginx!"** 默认欢迎页即表示服务正常。

## 5. 常用运维命令

- 启动 Nginx：`sudo systemctl start nginx`
- 停止 Nginx：`sudo systemctl stop nginx`
- 重启 Nginx：`sudo systemctl restart nginx`
- 热重载配置（不中断服务）：`sudo systemctl reload nginx`
- 设置开机自启动：`sudo systemctl enable nginx`
