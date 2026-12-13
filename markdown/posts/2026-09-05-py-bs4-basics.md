---
title: Python BeautifulSoup4 (bs4) 简单入门
date: 2026-09-05
tags: [Python, 爬虫, 数据处理]
description: 介绍 Python BeautifulSoup4（bs4）解析 HTML/XML 文档与提取文本的入门用法。
cover_ratio: 4/5
cover_color: sage
cover_quote: 用 BeautifulSoup4 轻松解析 HTML 结构并提取目标文本。
draft: false
---

在 Python 开发中，bf4指的是BeautifulSoup4，这是 Python 中一个常用的 HTML/XML 解析库。

通过代码抓取网页内容的时候，抓取到的内容通常十分杂乱，而我们（尤其是 RAG Agent）通常需要干净的纯文本，BeautifulSoup4 就是用来把抓取到的 HTML 转成可读的文本内容的。

我们可以总结bf4的主要功能如下：

1. 解析 HTML
2. 去掉标签与无用结构
3. 抽取正文内容
4. 让文档加载器能输出更干净的文本供 RAG 使用
