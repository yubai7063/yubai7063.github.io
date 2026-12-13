---
title: JavaScript 原始类型与对象包装（03）
date: 2026-09-19
tags: [JavaScript, 前端, 编程基础]
description: 梳理 JavaScript 原始类型与对象的核心差异，以及原始值在调用方法时如何通过临时对象包装器工作。
cover_ratio: 4/5
cover_color: sand
cover_quote: 原始值保持轻量，调用方法时才临时创建对象包装器。
draft: false
---

原始类型和对象之间的主要区别。

原始类型

- 是原始类型的值。
- 有 7 种原始类型：`string`、`number`、`bigint`、`boolean`、`symbol`、`null` 和 `undefined`。

一个对象

- 能够以属性的形式存储多个值。
- 可以通过 `{}` 创建，例如：`{name: "John", age: 30}`。JavaScript 中还有其他类型的对象：例如，函数也是对象。

每种原始类型都有不同的“对象包装器”，分别称为：`String`、`Number`、`Boolean`、`Symbol` 和 `BigInt`。因此，它们提供了不同的方法集。

例如，有一个字符串方法 str.toUpperCase()，它返回大写的 `str`。

其工作原理如下：

```javascript
let str = "Hello";

alert( str.toUpperCase() ); // HELLO
```

很简单，对吧？以下是 `str.toUpperCase()` 实际发生的过程：

1. 字符串 `str` 是一个原始类型。因此，在访问其属性时，会创建一个特殊的对象，该对象知道字符串的值，并拥有有用的方法，例如 `toUpperCase()`。
2. 该方法运行并返回一个新字符串（由 `alert` 显示）。
3. 这个特殊对象随后被销毁，只留下原始类型 `str`。

因此，原始类型可以提供方法，但它们仍然保持轻量级。

## Numbers

在现代 JavaScript 中，数字有两种类型：

1. JavaScript 中的常规数字以 64 位格式 [IEEE-754](https://en.wikipedia.org/wiki/IEEE_754) 存储，也称为“双精度浮点数”。这些是我们大多数时候使用的数字，本章将对此进行讨论。
2. BigInt 数字表示任意长度的整数。

### 更多的数字写法
