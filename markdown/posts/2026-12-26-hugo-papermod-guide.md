---
title: Hugo + PaperMod 静态博客建站指南
date: 2026-12-26
tags: [Hugo, 建站]
description: 记录使用 Hugo 与 PaperMod 主题搭建静态博客的核心目录结构、文章创建、封面配置与完整初始化流程。
cover_color: apricot
cover_quote: 从 hugo new site 到 PaperMod 主题上线，一份静态博客建站速查。
draft: false
---

本文记录使用 Hugo 搭建静态博客的基础流程，包括站点目录结构、PaperMod 主题安装、文章与封面配置以及完整的 Git 初始化步骤。

> 安装 Hugo 本身可直接参考官方文档，这里不再展开。

## 站点目录结构

使用 `hugo new site <site-name> --format yaml` 初始化后，核心目录如下：

| 目录 | 作用 |
| :--- | :--- |
| `content/` | 存放所有实际内容，包括 `posts`、`articles`、`pages` 及各类子目录 |
| `layouts/` | 用于覆盖主题模板，通常存放自定义页面布局 |
| `static/` | 存放所有静态资源，如图片、字体、图标等 |

## 新建文章与封面配置

### 新建文章

通过 CLI 在 `content/posts/` 下新建一篇 Markdown 文章：

```shell
hugo new posts/new-post.md
```

Hugo 会自动生成默认的 YAML front matter，也可以手动在对应目录新建 `.md` 文件并自行编写元信息。

### 为文章添加封面

在文章头部的 YAML front matter 中加入 `cover` 字段：

```yaml
---
title: "Title"
date: 2025-09-13T18:30:00+08:00
draft: false
cover:
  image: "imgs/cover.jpg"
  alt: "This is a post image."
  caption: "This is caption"
---
```

Hugo 会自动在 `static/` 目录下寻找 `imgs/cover.jpg` 作为封面图。

## 完整建站流程（以 PaperMod 为例）

1. 创建站点目录并进入：

```shell
hugo new site hugo-blog --format yaml
cd hugo-blog
```

2. 初始化 Git 仓库：

```shell
git init && git branch -M main
```

3. 以 Git Submodule 方式安装 PaperMod 主题：

```shell
git submodule add --depth=1 https://github.com/adityatelange/hugo-PaperMod.git themes/PaperMod
git submodule update --init --recursive
```

> 重新克隆仓库时，需要执行 `git submodule update --init --recursive` 以拉取子模块。

4. 在 `hugo.yaml`（或 `config.yml`）中启用主题：

```yaml
theme: "PaperMod"
```
