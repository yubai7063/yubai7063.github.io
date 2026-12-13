---
title: 思考总结：Python 中的 Callback、Hooks 与装饰器
date: 2026-09-19
tags: [Python, 设计模式, 思考]
description: 从 Python「函数是一等公民」出发，串联对比 Callback、Hooks 与装饰器三种机制的本质共性与设计差异。
cover_ratio: 4/5
cover_color: rose
cover_quote: Callback、Hooks 与装饰器看似不同，底层都是「函数作为一等公民」的组合艺术。
draft: false
---

在 Python 中，创建一个函数的时候通常会使用 `def` 关键字，为函数设计一个函数名，如：

```python
def foo(msg):
	print(msg)
```

此时，`foo` 在表面上是一个函数名，在底层中，通过 `type` 函数，可以检查变量名 `foo` 的数据类型：

```python
print(type(foo))
```

此时，`foo` 在表面上是一个函数名，在底层中，通过 `type` 函数，可以检查变量名 `foo` 的数据类型：

```python
print(type(foo))   # <class 'function'>
```

这说明**函数本身就是一个对象**，和 `int`、`str` 一样有自己的类型。既然是对象，它就可以被赋值、传递、返回、存储——这正是 [Callback](/blog/py-callback/)、[Py-Hooks](/blog/py-hooks/)、[Py-装饰器](/blog/py-decorators/) 三者共同的地基。

## 1、三者各自的本质

在展开共同点之前，先各自一句话回顾：

- **Callback（回调函数）**：把函数 A 作为参数传给函数 B，由 B 在内部决定何时调用 A。本质是**控制权转移**——你不再直接调用，而是交给另一个流程。
- **Hook（钩子）**：框架在固定生命周期阶段，去调用你提前注册好的函数。本质是**在不修改主流程的前提下，把额外逻辑插入到某个执行阶段**。
- **Decorator（装饰器）**：在函数定义时，用一个「接收函数、返回函数」的高阶函数把它包装成增强版。本质是**高阶函数 + `@` 语法糖**。

## 2、底层共同点

把三者拆到最底层，会发现它们共享同一套机制：

1. **函数是一等对象**：三者都依赖「函数可以被当作值传来传去」这一事实；
2. **延迟调用**：三者都不是当场调用函数，而是把它交给某个机制，在**特定时机**才触发；
3. **行为注入而非改写**：三者都遵循「不修改原逻辑，通过外部注入增加行为」的思路。

可以用一个统一模型概括三者：

```text
定义/注册阶段：函数被当作对象，传递出去
        ↓
触发阶段：在某个时机，由某一方主动调用这个函数
```

三者的差异，只在这个模型的「两个维度」上：

- **谁掌握调用权**（触发方是谁）；
- **传递发生在什么时机**（注册阶段 / 调用时 / 定义时）。

## 3、对比表

| 维度 | Callback | Hook | Decorator |
|------|----------|------|-----------|
| 传递时机 | 调用时作为参数传入 | 提前注册进列表 | 函数定义时（语法糖） |
| 触发方 | 被调用函数内部 | 框架主流程的固定生命周期点 | 包装函数（调用原函数名时触发） |
| 控制权 | 转移给被调用方 | 留在框架，按生命周期调用 | 被装饰器接管一层 |
| 强调点 | 调用方式 | 插入位置 | 包装增强 |
| 典型场景 | 异步回调、事件回调 | 训练生命周期、插件系统 | 计时 / 日志 / 缓存 / 注册 |

## 4、三者并非互斥，而是可以组合

三者不是平行互斥的概念，而是**同一能力的不同表达**，实际工程中常常嵌套使用。最典型的组合是：**用装饰器注册 Hook，Hook 内部再遍历调用 Callback**。

```python
hooks = []

def register_hook(func):
    """装饰器：把函数登记进 hook 列表。"""
    hooks.append(func)
    return func


@register_hook
def on_epoch_end(loss):           # 这个函数既是一个 hook，也是一个被回调的对象
    print(f"[hook/callback] loss={loss}")


def train():
    for epoch in range(2):
        loss = 1.0 / (epoch + 1)
        for hook in hooks:        # 框架在生命周期点触发
            hook(loss)            # 这一步就是 callback 的调用

train()
```

在这个例子里：

- `on_epoch_end` 被 `@register_hook` 装饰 → 用到了 **Decorator**；
- 它被登记进 `hooks`，在 `train` 的 epoch 结束点被调用 → 用到了 **Hook**；
- 它作为函数被传进循环、由主流程在内部调用 → 这正是 **Callback** 的调用方式。

## 5、结论

> Callback、Hook、Decorator 三者表面上是不同概念，底层却共享同一个机制：**函数是一等对象，被传递并在某个时机被调用**。它们的差异只在于「谁掌握调用权」与「传递发生在什么时机」——Callback 强调调用方式，Hook 强调插入位置，Decorator 强调包装增强。

相关笔记：

- [Py-回调函数(Callback)](/blog/py-callback/)
- [Py-Hooks](/blog/py-hooks/)
- [Py-装饰器](/blog/py-decorators/)
