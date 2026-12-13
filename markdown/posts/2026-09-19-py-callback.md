---
title: Python 回调函数（Callback）机制
date: 2026-09-19
tags: [Python, 编程基础, 设计模式]
description: 理解 Python 中的回调函数（Callback）：把函数当作参数传递并在合适时机触发的设计模式。
cover_ratio: 4/5
cover_color: apricot
cover_quote: 把函数作为参数交出去，让框架在合适的时机反过来调用它。
draft: false
---

> 相关传送门[机制反思](/blog/py-callback-hooks-decorators-summary/)

Callback，中文一般叫“回调函数”。

简单理解：

> 把一个函数 A 作为参数传给另一个函数 B，  
> 然后由函数 B 在合适的时候调用函数 A。

也就是说，callback 不是你直接调用的，而是“交给别人，在特定时机帮你调用”。

## 1、简例

下面是一个简单的案例：

```python
def say_hello():
    print("Hello, world!")


def run_callback(calllback):
    print("prepare to execute callback function.")
    calllback()
    print("callback function executed.")


run_callback(say_hello)
```

这里的 `say_hello` 就是一个 callback。

> 注意：传函数的时候不要写括号。

## 2、callback 核心思想

普通调用是这样：

```text
say_hello()
```

我现在就调用它。

Callback 是这样：

```text
run_callback(say_hello)
```

我把 `say_hello` 交给 `run_callback`，让它决定什么时候调用。所以 callback 的本质是**控制权转移**。

你不再直接控制函数什么时候执行，而是把函数交给另一个流程。

## 3、带参数的 callback

callback 也可以接受参数：

```python
def print_info(info):
    print(f"info: {info}")


def calculate(a, b, callback):
    result = a + b
    callback(result)


calculate(10, 20, print_info)
```

## 5、应用场景

Callback 常用于主流程负责做事情，但具体“做完以后怎么办”，交给外部传入的情况。

例如：

```python
def download_file(url, on_success):
    print(f"downloading: {url}")
    data = "file content"
    on_success(data)


def save_file(data):
    print(f"saving: {data}")


download_file("https://downlaod.itis.com", save_file)
```

## 6、常见的callback形式

这里列举几种常见的 callback 的形式。

### 6.1. 普通函数作为 callback

### 6.2. lambda 作为 callback

### 6.3. 类函数作为 callback
