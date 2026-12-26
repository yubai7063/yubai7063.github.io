---
title: VS Code 配置 Prettier 默认格式化
date: 2026-12-26
tags: [VSCode, Prettier, 开发环境]
description: 记录在 VS Code 中将 Prettier 设为默认格式化工具的方法，以及解决无配置文件时格式化不生效的问题。
cover_color: lavender
cover_quote: 装完插件右键格式化不生效？关掉 Require Config 或补一个 .prettierrc 就行。
draft: false
---

Prettier 是 VS Code 中常用的代码格式化插件，以下是基础配置步骤与常见踩坑点。

## 设置为默认格式化工具

安装 Prettier 插件后：

1. 按 `Ctrl+Shift+P`（macOS 为 `Cmd+Shift+P`）打开命令面板；
2. 搜索并选择 `Format Document`；
3. 选择「配置默认格式化程序」，指定为 `Prettier`。

## 解决「格式化文档」无反应的问题

当项目根目录没有 Prettier 配置文件时，右键执行「格式化文档」往往没有效果，原因是插件设置中默认启用了 **`Require Config`** 选项。

在项目根目录新建 `.prettierrc` 文件，写入常用规则即可生效：

```json
{
  "semi": false,
  "singleQuote": true
}
```
