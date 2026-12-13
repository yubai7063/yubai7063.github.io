---
title: macOS 上 EasyTier 与 Stash 共存的网卡绑定配置
date: 2026-09-22
tags: [macOS, EasyTier, Stash, 网络]
description: "macOS 上同时运行 EasyTier 与 Stash 时，先用 route 查出公网出口与虚拟网卡接口，再在 Stash 覆写里用 type: direct 加 interface-name 把两类流量分别绑到指定接口。"
cover_ratio: 4/5
cover_color: rose
cover_quote: DIRECT 只是不走代理，把流量钉到指定网卡才是 utun 共存的关键。
draft: false
---

EasyTier 和 Stash 都会在 macOS 上创建 utun 虚拟网卡。两者同时运行时，容易出现 EasyTier 报 `No route to host`、连不上公网中继，或者虚拟网段流量被 Stash 接管。问题往往不在规则写错，而在于 `DIRECT` 只表示不走代理节点，并没有指定流量从哪张网卡发出。

本篇假设已按 [macOS 上按需运行 EasyTier 的最小安装与配置](/blog/macos-easytier-minimal-setup/) 装好 macOS 客户端；服务器端部署可参考 [Linux 上配置 EasyTier 并设置 systemd 常驻](/blog/linux-easytier-systemd/)。

## 一、为什么 DIRECT 不够

常见写法是：

```yaml
rules:
  - IP-CIDR,10.126.126.0/24,DIRECT,no-resolve
  - IP-CIDR,1.2.3.4/32,DIRECT,no-resolve
```

`DIRECT` 的语义是流量进入 Stash 后不交给代理节点，但出口仍由系统路由决定。Stash 启动时会改动系统路由表，EasyTier 发往虚拟网段和公网中继的包可能被送进 Stash 自己的 utun，于是出现连不上节点、ping 不通。

Stash 的 macOS 版允许给 `type: direct` 的出站指定 `interface-name`，把出口钉在指定网卡上，官方也用它处理 Stash 与其他 VPN 共存的场景。两类流量要绑到不同的网卡：

```text
EasyTier 公网中继 → 实际公网接口 en0 → Internet
EasyTier 虚拟网段 → EasyTier 的 utun  → 虚拟网络
```

## 二、先确认接口

`utun` 编号是动态分配的，必须先实测再写配置。为避免 Stash 自己的 utun 干扰判断，先退出 Stash，再启动 EasyTier：

```bash
et
```

保持 EasyTier 在前台运行，另开一个终端执行：

```bash
# 公网中继地址
route -n get 1.2.3.4 | grep interface

# 虚拟网络里的节点地址
route -n get 10.126.126.1 | grep interface
```

第一条查访问公网中继时会走哪张网卡，通常返回 `en0`；第二条查虚拟网络，应当返回 EasyTier 创建的 utun。去掉 `grep` 可以看到完整的路由决策，重点关注 `gateway:` 与 `interface:` 两行。

这两个命令问的是系统当前按路由表打算把包从哪张网卡发出去，不等于某个进程一定绑定了这张网卡。必要时再确认一次：

```bash
ifconfig utun6
netstat -rn | grep utun6
```

`en0`、`utun6` 是网络接口名，日常口语里可以当作网卡标识；配置项 `interface-name` 要填的就是这个名字本身。

## 三、写进 Stash 覆写

在 Stash 中新建一个独立覆写：

```yaml
name: easytier-direct
desc: EasyTier 与 Stash 共存，绑定指定网络接口

proxies:
  # 公网中继走本机实际联网接口
  - name: easytier-public
    type: direct
    interface-name: en0

  # 虚拟网段走 EasyTier 的 utun
  - name: easytier-vnet
    type: direct
    interface-name: utun6

rules:
  - IP-CIDR,1.2.3.4/32,easytier-public,no-resolve
  - IP-CIDR,10.126.126.0/24,easytier-vnet,no-resolve
```

示例里的 `en0`、`utun6` 与 `1.2.3.4` 都要替换成实测结果和本机实际的中继地址，不要照抄。

Stash 覆写会把数组内容插入原配置对应数组的前面，所以这两条 `rules` 会先于订阅规则匹配；出站已在规则里显式指定，也不会再被默认的 `DIRECT` 行为接管。

## 四、启动顺序

utun 编号随启动顺序变化，推荐固定成这个顺序：

```text
① 关闭 Stash
② 启动 EasyTier
③ route -n get 10.126.126.1 | grep interface 查出当前接口
④ 编号有变化就改覆写里的 interface-name
⑤ 启动 Stash
```

例如原来 EasyTier 是 `utun6`，重启后变成 `utun7`，就要把覆写里的 `interface-name: utun6` 改成 `utun7`。反过来先开 Stash 再开 EasyTier，既容易改变 utun 编号，也更容易出现路由冲突。

## 五、验证

两边都开启后：

```bash
easytier-cli peer    # 应能看到已连接节点
easytier-cli node    # 确认本机虚拟地址已分配
ping 10.126.126.1    # 虚拟网段可达
```

同时确认 Stash 仍能正常代理公网流量。四项都通，说明两边互不干扰。

## 六、再出问题时的排查顺序

出现 `No route to host` 时先关掉 Stash。如果 EasyTier 立刻恢复，基本可以确定仍是 Stash 与 EasyTier 之间的路由或 utun 冲突。

然后重新执行第二节的两条 `route -n get` 命令，确认公网中继走的仍是实际公网接口、虚拟网段走的仍是 EasyTier 的 utun，再核对覆写里的 `interface-name` 是否还对应当前接口名。

## 待确认

- 接口名与 utun 编号都是运行时实测值，换网络环境或重启后需要复查；
- 本篇整理自一次实际排障记录：排障时使用的虚拟网段是 DHCP 默认的 `10.126.126.0/24`，而 [macOS 上按需运行 EasyTier 的最小安装与配置](/blog/macos-easytier-minimal-setup/) 记录的是 `10.88.0.0/24`，落地前需要按当前实际网段对应替换；
- 若 EasyTier 后续版本支持固定虚拟网卡名，启动顺序的约束可以简化。
