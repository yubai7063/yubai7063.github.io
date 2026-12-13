---
title: npm 包管理器常用命令与依赖管理
date: 2026-09-19
tags: [Node.js, npm, 开发环境]
description: 介绍 Node.js 标准包管理器 npm 的依赖安装、版本管理、package.json 与脚本运行方式。
cover_ratio: 4/5
cover_color: rose
cover_quote: package.json、依赖树与 npm scripts：日常高频操作速查。
draft: false
---

`npm` 是 Node.js 的标准包管理器。最初，npm 只是用来下载和管理 Node.js 包依赖的工具，但如今它已成为前端 JavaScript 开发中常用的工具。

> [**Yarn**](https://yarnpkg.com/) 和 [**pnpm**](https://pnpm.io/) 是 npm 命令行工具的替代品，也可以了解一下它们。

`npm` 负责安装、更新和管理项目依赖的下载。依赖是预构建的代码片段，例如库和包，是 Node.js 应用程序运行所必需的。

如果项目包含 `package.json` 文件，运行以下命令

```text
npm install
```

即可在 `node_modules` 文件夹中安装项目所需的所有内容，若该文件夹不存在则会自动创建。

也可以通过运行以下命令来安装特定的包：

```text
npm install <package-name>
```

此外，从 npm 5 开始，该命令会将 `<package-name>` 添加到 `package.json` 文件的 _dependencies_ 中。在版本 5 之前，你需要添加 `--save` 标志。

更新操作同样简单，只需运行

```text
npm update
```

`npm` 会检查所有包，寻找满足版本约束的更新版本。

也可以指定更新单个包：

```text
npm update <package-name>
```

可以通过运行以下命令来安装特定版本的包：

```text
npm install <package-name>@<version>
```

package.json 文件支持一种格式，用于指定可通过以下方式运行的命令行任务：

```text
npm run <task-name>
```

例如：

```json
{
	"scripts": {
		"start-dev": "node lib/server-development",
		"start": "node lib/server-production"
	}
}
```

使用此功能运行 Webpack 非常常见：

```text
{
	"scripts": {
		"watch": "webpack --watch --progress --colors --config webpack.conf.js",
		"dev": "webpack --progress --colors --config webpack.conf.js",
		"prod": "NODE_ENV=production webpack -p --config webpack.conf.js"
	}
}
```

因此，与其输入那些容易忘记或打错的长命令，你可以运行

```text
$ npm run watch
$ npm run dev
$ npm run prod
```
