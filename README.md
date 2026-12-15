# Cat Blog ฅ^•ﻌ•^ฅ

采用 **小红书风格瀑布信息流** 布局的极简个人博客（设计规范见 [DESIGN.md](./DESIGN.md)，参考 [VoltAgent/awesome-design-md](https://github.com/voltagent/awesome-design-md)），使用 **Rust** 编写 Markdown → HTML 编译引擎，并通过 GitHub Actions 自动构建和部署到 GitHub Pages。

## 目录结构

```text
.
├── markdown/              # 原始 Markdown 内容与站点配置
│   ├── site.toml          # 站点标题、简介、域名等配置
│   ├── index.md           # 首页自我介绍
│   ├── about.md           # 关于页面 (/about/)
│   ├── now.md             # 近况页面 (/now/)
│   └── posts/             # 博客文章 (YYYY-MM-DD-slug.md)
├── engine/                # Rust Markdown -> HTML 编译引擎
│   ├── Cargo.toml
│   ├── assets/style.css   # 极简浅色/深色主题样式
│   └── src/
├── html/                  # 编译生成的静态站点产物
└── .github/workflows/
    └── deploy.yml         # GitHub Actions 自动构建与部署配置
```

## 本地使用

### 1. 构建静态 HTML

```bash
cargo run --manifest-path engine/Cargo.toml -- build
```

### 2. 本地实时预览

内置了零依赖的轻量静态 HTTP 服务器，构建完成后自动在 `http://127.0.0.1:8080` 提供预览：

```bash
cargo run --manifest-path engine/Cargo.toml -- serve
# 指定端口
cargo run --manifest-path engine/Cargo.toml -- serve --port 3000
```

## 写作指南

在 `markdown/posts/` 下新建 `.md` 文件（推荐命名 `YYYY-MM-DD-your-slug.md`）：

```markdown
---
title: 文章标题
date: 2026-12-04
tags: [随笔, Rust]
description: 可选的摘要，用于卡片预览、SEO 与 RSS
cover: /assets/cover.jpg    # 可选：自定义封面图（留空则自动取正文首图，无图则生成文字封面卡）
cover_ratio: 3/4            # 可选：封面纵横比（3/4, 4/5, 5/6, 1/1, 4/3, 16/10）
cover_color: rose           # 可选：无图文字封面配色（rose, apricot, sage, sky, lavender, sand）
cover_quote: 一句封面金句    # 可选：无图文字封面的主视觉文案
draft: false
---

正文支持标准 CommonMark 与 GFM（表格、删除线、任务列表、脚注、标题锚点）。
```

- 静态资源（图片等）可放入 `markdown/assets/`，构建时会自动复制到 `html/assets/`，文章内用 `/assets/xxx.png` 引用。
- 在 `markdown/` 根目录新增任意 `.md` 文件（如 `links.md`）会自动生成独立页面 `/links/`。

## GitHub Pages 自动部署

推送到 `main` 分支后，`.github/workflows/deploy.yml` 会自动编译 `engine/`、将 `markdown/` 编译为 `html/` 并部署到 GitHub Pages。

首次启用时，请在 GitHub 仓库的 **Settings → Pages → Build and deployment → Source** 中选择 **GitHub Actions**。

## 莱茵图片档案（实验分支，本地预览）

`RhineLabUI/` 仍是固定版本的原版子模块。实验构建只改动临时副本，保留上游的开场、轨迹
和 3D 查看器。博客 Markdown 经现有 Rust 编译器处理，草稿不会进入阵列。每篇文章对应
一个逻辑槽位，按首个标签分行；每个槽位显示文章封面，缺图时生成标题封面。
近看或抽取档案时可以看大图，点击「阅读原文」打开现有文章地址。

```bash
git submodule update --init
node rhine-blog/build.mjs
python3 -m http.server 8080 --bind 127.0.0.1 --directory html-rhine
```

访问 <http://127.0.0.1:8080/rhine/?scene=archive> 直接进入阵列；
去掉查询参数体验原版开场。构建需要 Rust、Node.js 和 npm；正式博客和 GitHub Pages 工作流不变。
此预览引用上游资源，是否可对外发布须分别核对上游项目的 MIT 声明与其中第三方素材的许可。
