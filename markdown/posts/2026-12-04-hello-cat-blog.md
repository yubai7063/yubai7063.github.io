---
title: 你好，Cat Blog ฅ^•ﻌ•^ฅ
date: 2026-12-04
tags: [随笔, Rust, 建站]
description: 用 Rust 打造的极简 Bear 风格个人博客正式上线。
---

这是 **Cat Blog** 的第一篇文章。

受 [Bear Blog](https://bearblog.dev) 的启发，我希望自己的个人博客足够轻、足够快、足够克制：只需要专注在 `markdown/` 里写字，剩下的编译和发布都交给 `engine/` 与 GitHub Actions。

## 为什么自己写编译引擎？

现成的静态站点生成器很多，但用 Rust 自己写一个小型编译器有几个特别让人开心的地方：

1. **完全掌控**：每一行 HTML、每一条 CSS 变量都在自己手里。
2. **极速编译**：只依赖 `pulldown-cmark`，毫秒级把整个博客编成静态 HTML。
3. **零运行时负担**：不依赖庞大的前端构建链，页面默认支持系统深浅色模式与手动切换。

## 排版元素测试

下面顺便测试一下常用的 Markdown 语法效果：

> 好的工具应该像空气一样安静，让你忘记它的存在，只专注于表达本身。

行内代码像这样：`cargo run --manifest-path engine/Cargo.toml`，代码块如下：

```rust
fn main() {
    println!("ฅ^•ﻌ•^ฅ Hello, Cat Blog!");
}
```

### 仓库结构一览

| 目录 | 职责 | 说明 |
| --- | --- | --- |
| `markdown/` | 内容源码 | 存放 `site.toml`、独立页面与 `posts/*.md` |
| `engine/` | 编译引擎 | Rust 编写的 Markdown → HTML 编译器 |
| `html/` | 静态产物 | 编译输出的纯静态站点，由 GitHub Pages 托管 |

### 接下来的小计划

- [x] 用 Rust 实现 Markdown → HTML 编译引擎
- [x] 支持浅色 / 深色模式与标签归档
- [x] 配置 GitHub Actions 自动构建部署
- [ ] 持续写下更多值得留存的文字

如果你喜欢这篇小文，不妨点一下左下角的「摸摸猫」`ฅ^•ﻌ•^ฅ`。
