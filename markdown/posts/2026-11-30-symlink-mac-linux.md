---
title: 软链接及相关语法（Mac/Linux）
date: 2026-11-30
tags: [Linux, macOS, 命令行, Git]
description: macOS / Linux 下软链接（ln -s）的核心原则、避坑指南，以及结合 eza 与 Git 同步 .claude/skills 和 .agents/skills 的实战速查。
cover_ratio: 4/5
cover_color: sage
cover_quote: ln -s：用一条相对路径软链接，优雅同步多工具目录。
draft: false
---

软链接（Symbolic Link / Symlink）是一个指向另一个文件或目录路径的独立引用文件，相当于系统级的“快捷方式”。

**基本命令（macOS / Linux）**：

```bash
ln -s <目标真实路径> <软链接路径>
```

-   `-s`（`--symbolic`）：创建符号链接（不加 `-s` 默认创建硬链接；`ln` 没有 `-ls` 参数，切勿与 `ls -l` 混淆）。

**核心原则**：

1.  **链接路径本身不能已存在**：如果 `.agents/skills` 已经是一个真实目录，直接 `ln -s` 会把链接建在里面（变成 `.agents/skills/skills`）。需先备份或移除原目录。
2.  **父目录必须已存在**：创建 `.agents/skills` 前，需保证 `.agents/` 目录已存在（`mkdir -p .agents`）。
3.  **优先使用相对路径**：目标路径相对于**软链接所在的目录**计算。例如 `.agents/skills` 指向同级的 `.claude/skills`，应写 `../.claude/skills`，这样移动整个项目文件夹或跨机器同步时不会断链。

## 二、 实战案例：同步 `.claude/skills` 与 `.agents/skills`

在项目根目录将 `.agents/skills` 软链接到 `.claude/skills`，实现两套 Agent 工具共享同一份技能目录。

### 1. 创建与验证

```bash
# 1. 确保父目录与源目录存在（若已有真实 .agents/skills 需先清理）
mkdir -p .agents .claude/skills

# 2. 创建软链接
ln -s ../.claude/skills .agents/skills

# 3. 查看链接指向与内部文件（eza / ls）
eza -la .agents                  # 确认显示 skills -> ../.claude/skills
eza -la .agents/skills .claude/skills  # 确认两边列出的内容一致
```

### 2. 删除与清理软链接

删除软链接时，只需删掉链接本身，不会影响指向的源目录：

```bash
# 正确：路径末尾不加斜杠 /
rm .agents/skills
```

-   **避坑提醒**：
    -   **不要在链接名末尾加 `/`**（如 `rm .agents/skills/`），避免部分工具将其解析为操作源目录内部。
    -   **慎用 `rm -rf`**：删单个软链接直接用 `rm`，防止误操作连带删除源目录数据。

## 三、 配套工具速查：`eza` 与 `Git`

### 1. `eza` 查看隐藏目录与软链接

-   `eza -a`：显示隐藏文件和目录（以 `.` 开头的条目，如 `.claude`、`.agents`）。
-   `eza -la`：以长列表显示包含隐藏项的详细信息（权限、大小、软链接指向 `->`）。
-   `eza -aT --level=2`：以树状结构展开 2 层目录，直观检查隐藏目录与软链接层级。
-   *注*：`eza` 中 `-s` 是 `--sort <字段>`（必须接排序字段），查看详情用 `-l`，查看块大小用 `-S`。

### 2. `Git` 对软链接的跟踪与排查

-   **跟踪方式**：Git 原生支持跟踪符号链接（存储的是指向路径的文本，而非复制一份文件）。

-   **查看索引状态**：

    ```bash
    git ls-files -s .agents/skills
    ```

    -   输出以 **`120000`** 开头，表示该路径在 Git 索引中记录为**符号链接**。
    -   如果重建后的软链接指向与 `HEAD` 中一致，`git status` 不会显示任何变更。

-   **排查忽略规则**：

    ```bash
    git check-ignore -v <路径>
    ```

    -   有输出：显示命中了哪一行 `.gitignore` 规则。
    -   无输出（退出码 `1`）：未被 `.gitignore` 忽略（若也没出现在 `git status`，通常是因为已被 Git 跟踪且内容未变）。

-   **清理占位文件**：当 `.agents` 目录下已有被跟踪的软链接后，原本用于占位的 `.agents/.gitkeep` 可直接删除（`rm .agents/.gitkeep`），保持工作区干净。
