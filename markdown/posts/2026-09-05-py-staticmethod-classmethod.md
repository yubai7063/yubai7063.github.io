---
title: Python 静态方法（staticmethod）与类方法（classmethod）
date: 2026-09-05
tags: [Python, 编程基础]
description: 对比 Python 中 @staticmethod 与 @classmethod 的定义、参数传递、调用方式与适用场景。
cover_ratio: 4/5
cover_color: sky
cover_quote: 不依赖实例状态时，分清 staticmethod 与 classmethod 的职责边界。
draft: false
---

## staticmethod

Python 的静态函数和 Java 中的静态函数相同，这样的函数不需要传入 `self` 参数，仅表示函数与类的从属关系，而不需要涉及到类实例本身。

staticmethod 的意义主要有这么几点：

1. 提供更好的从属关系和封装效果；
2. 这类方法可以直接用类名调用，而不需要创建类实例；

> 注：尽管静态方法和实例无关，但是实例仍然可以调用静态方法。

## classmethod

classmethod 同样将函数绑定在类上，而不是类产生的对象上，区别在于，classmethod 的第一个 argment 是这个 class（实际调用的时候不会传递）。
