---
title: uv 小规模运行脚本方案
date: 2026-09-05
tags: [Python, uv, 开发环境, 命令行]
description: 使用 uv 运行 Python 脚本、声明内联依赖、管理 Python 版本兼容性与创建轻量虚拟环境的速查方案。
cover_ratio: 4/5
cover_color: sand
cover_quote: 一条 uv run 搞定单脚本内联依赖与轻量虚拟环境，不再折腾手配 venv。
draft: false
---

## 1. 单一脚本运行方案

### 基础运行方式

如果脚本中只依赖 Python 标准库，或者当前环境已经安装了所需依赖，可以直接运行：

```shell
uv run script.py
```

### 声明内联依赖

如果脚本需要第三方库，可以在脚本顶部使用 toml 格式的注释块（`/// script`）声明依赖。uv 运行该脚本时，会自动创建一个临时的、隔离的虚拟环境，下载这些包并执行脚本。

```py
# /// script
# dependencies = [
#   "requests",
#   "rich",
# ]
# ///

import requests
from rich.console import Console

Console().print("[bold green]依赖自动加载成功！[/bold green]")
```

此时的运行方式依然是：

```shell
uv run app.py
```

### 命令行快捷操作

如果不想手动编写上述的 toml 注释，可以用 `uv add` 命令将依赖自动注入到现有脚本中：

```shell
# 自动在 app.py 顶部生成或更新依赖块
uv add --script app.py requests rich
```

### Python 版本管理和兼容性

当不指定 python 版本直接运行 `uv run` 时，uv 会按照以下优先级寻找 python：

1. 已激活的虚拟环境；
2. 本地配置文件（当前或者父目录下的 `.python-version` 文件）；
3. 系统环境变量（Path）中默认的 Python；
4. 自动下载（仅当前系统完全没有 python 的时候，才会下载最新的稳定版）；

如果系统默认的 Python 版本（如 3.13）与脚本依赖的包不兼容（例如某包只支持 `<3.12`），**`uv` 会直接报错停止，而不会盲目猜测并降级版本**。这是为了保证环境的确定性和严谨性。

---

提供两个解决方案。

方法1：临时在命令行中指定 python 版本，则即使本地没有这个版本，uv 也会下载它并在隔离环境中使用：

```shell
uv run --python 3.13 app.py
```

方法2：在脚本中声明版本限制（最佳实践） 为了让脚本在任何机器上都可以“即插即用”，最稳妥的方法是在内联注释中添加 `requires-python` 字段：

```python
# /// script
# requires-python = ">=3.10, <3.12"
# dependencies = [
#   "some-strict-package",
# ]
# ///
```

**效果：** 只要加了这行代码，如果用户当前的 Python 不符合要求，`uv` 就会**静默且自动地**去后台下载一个符合条件（如 3.11）的 Python 版本来运行这个脚本，整个过程对用户完全无感。

---

下面是一个快速总结：

| 需求                 | 命令 / 写法                                       |
| -------------------- | ------------------------------------------------- |
| 运行普通脚本         | `uv run script.py`                                |
| 使用特定 Python 运行 | `uv run --python 3.10 script.py`                  |
| 注入依赖到脚本       | `uv add --script script.py <package_name>`        |
| 移除脚本中的依赖     | `uv remove --script script.py <package_name>`     |
| 内联依赖格式         | `# /// script` `# dependencies = ["pkg"]` `# ///` |
| 内联版本限制格式     | `# requires-python = ">=3.10"` (放在 script 块内) |

## 2. 小规模极简虚拟环境

当拥有一个由少量 python 脚本组成的小目录的时候，不需要复杂的项目打包（不需要 `pyproject.toml`），只需要一个干净的、互相隔离的依赖环境的时候，使用 uv 的极简环境管理功能。

**创建虚拟环境。**

使用命令 `uv venv` 可以快速创建一个 `.venv` 虚拟环境，通过 `uv venv --python 3.13` 可以指定该环境中的 python 版本。

**安装依赖。**

uv 可以自动识别目录中的 `.venv` 虚拟环境，当存在虚拟环境的时候，使用 `uv pip install xxx` ，uv 会自动把包安装到虚拟环境中。

**运行脚本。**

同上，当存在虚拟环境的时候，使用 `uv run app.py`，uv 会自动通过虚拟环境的 python 解释器运行脚本。

**导出环境。**

使用以下命令导出当前环境依赖：

```shell
uv pip freeze > requirements.txt
```

复现环境的时候，使用以下步骤：

```shell
# 1. 创建环境
uv venv

# 2. 根据清单极速安装依赖
uv pip install -r requirements.txt
```

**快速总结。**

| 场景         | `uv` 极简命令               | 传统 Python 对应命令对比              |
| ------------ | --------------------------- | ------------------------------------- |
| **创建环境** | `uv venv`                   | `python -m venv .venv`                |
| **安装包**   | `uv pip install <pkg>`      | *(需先激活)* `pip install <pkg>`      |
| **批量安装** | `uv pip install -r req.txt` | *(需先激活)* `pip install -r req.txt` |
| **运行代码** | `uv run main.py`            | *(需先激活)* `python main.py`         |
| **导出依赖** | `uv pip freeze > req.txt`   | *(需先激活)* `pip freeze > req.txt`   |
