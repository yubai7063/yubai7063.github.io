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

## 莱茵档案模式（实验）

共用现有 Rust/Markdown 编译管线，只有 `/blog/` 改为档案阵列。
每个主分类一行，每篇文章只占一个槽位；实验版取文章的第一个标签作为主分类，没标签的文章归入「未分类」。
每行按日期倒序。3D 版直接使用 [LBEILC/RhineLabUI](https://github.com/LBEILC/RhineLabUI) 的 Three.js
`ArchiveScene`、原分镜参数、阵列波浪、材质与抽取逻辑（MIT，固定至
`928aed6c01d8869254fd62e2a0fce872aeca475a`）。Cat Blog 提供文章数据和新建档案盒模型。
没有分发原作标志、PV 音频、世界观内容或带铭文的模型。上游许可证保留在打包文件开头。

拖动或按方向键翻阅，点选抽取，用「阅读文章」打开原网页，Esc 归位。
WebGL 不可用时仍可读文字目录。原有 Rust 模式不需要 Node.js。

```bash
# 默认朴素版（不变）
cargo run --manifest-path engine/Cargo.toml -- build

# 实验 3D 版，仅第一次需要安装编译依赖
npm --prefix rhine-frontend ci
npm --prefix rhine-frontend run preview
# 打开 http://localhost:8080/blog/
```

可用 `npm --prefix rhine-frontend run build` 构建独立的 `html-rhine/`。
首次打包会拉取固定版本的 RhineLabUI 源码；生成页面在浏览器端不依赖 CDN。
仅运行 `cargo run --manifest-path engine/Cargo.toml -- serve --theme rhine` 时，如果没有先构建 3D 前端，将显示文字目录。
文章 URL、正文、首页、标签页、RSS 和 GitHub Pages 工作流不变。
