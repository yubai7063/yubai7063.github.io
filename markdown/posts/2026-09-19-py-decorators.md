---
title: Python 装饰器原理与实践
date: 2026-09-19
tags: [Python, 编程基础, 设计模式]
description: 系统梳理 Python 装饰器的闭包原理、@ 语法糖、带参装饰器以及它与 Callback、Hooks 的边界与联系。
cover_ratio: 3/4
cover_color: lavender
cover_quote: 不改动原函数代码，用一层包装优雅地增强行为。
draft: false
---

装饰器（decorator）是一种用 `@` 语法包装函数的机制，可以在**不修改原函数代码**的前提下，给它增加额外能力（计时、日志、缓存、注册、权限校验等）。

> 装饰器本质上是**「接收函数、返回函数」的高阶函数**，`@deco` 只是一层语法糖。

相关笔记：[机制反思](/blog/py-callback-hooks-decorators-summary/)、[Py-Hooks](/blog/py-hooks/)、[Py-回调函数(Callback)](/blog/py-callback/)

## 1、前置：函数是一等对象

要理解装饰器，先要接受一件事：在 Python 中**函数是一个对象**，可以像普通变量一样被赋值、传递、返回。

```python
def foo(msg):
    print(msg)

bar = foo          # 函数可以被赋值给另一个变量名
bar("hello")       # hello

print(type(foo))   # <class 'function'>
```

这意味着函数可以作为参数传给另一个函数（这就是 [Callback](/blog/py-callback/)），也可以作为返回值被另一个函数返回（这就是装饰器）。

## 2、最简装饰器与语法糖

先看一个不依赖 `@` 的写法：定义一个「包装函数」，它接收原函数、返回一个新函数。

```python
import time

def timer(func):
    """接收一个函数，返回一个带计时能力的新函数。"""
    def wrapper(*args, **kwargs):
        start = time.time()
        result = func(*args, **kwargs)        # 在合适时机调用原函数
        print(f"{func.__name__} 耗时 {time.time() - start:.4f}s")
        return result
    return wrapper
```

手动包装：

```python
def train():
    time.sleep(0.1)
    print("training done.")

train = timer(train)     # 用 timer 包装 train，再把结果赋回 train
train()
# training done.
# train 耗时 0.1xxx s
```

`@` 语法糖让上面这步在**定义时**自动完成：

```python
@timer
def train():
    time.sleep(0.1)
    print("training done.")

train()
```

> 也就是说，下面两段完全等价：
>
> ```python
> @timer
> def train(): ...
> ```
>
> ```python
> def train(): ...
> train = timer(train)
> ```

## 3、装饰器的执行时机

一个容易踩坑的点：**装饰器在函数定义时（即模块导入时）就执行，而不是函数调用时**。

```python
def deco(func):
    print(f"[deco] 正在装饰 {func.__name__}")
    return func

@deco
def f():
    print("f 被调用")
```

仅仅导入这个模块，就会打印 `[deco] 正在装饰 f`；而 `f()` 调用时才打印 `f 被调用`。

理解这一点有助于解释为什么很多框架（FastAPI 路由、pytest fixture、[Hooks](/blog/py-hooks/) 注册）只要在函数上写一行 `@xxx`，框架就能"自动发现"它——因为导入时装饰器就已经跑过了。

## 4、带参数的装饰器

当装饰器自己也需要参数（比如 `@retry(times=3)`）时，需要再往外嵌一层：**外层接收参数，中层接收函数，内层做包装**。

```python
def repeat(times):
    """外层：接收装饰器参数。"""
    def decorator(func):
        """中层：接收被装饰函数。"""
        def wrapper(*args, **kwargs):
            """内层：实际包装逻辑。"""
            for i in range(times):
                result = func(*args, **kwargs)
            return result
        return wrapper
    return decorator


@repeat(times=3)
def greet(name):
    print(f"hello {name}")


greet("tianyubai")
# hello tianyubai
# hello tianyubai
# hello tianyubai
```

记忆方法：**参数多一层，就多一层函数嵌套**。无参装饰器 2 层（deco + wrapper），带参装饰器 3 层（repeat + decorator + wrapper）。

## 5、functools.wraps：保留原函数信息

被装饰后，`train.__name__` 会变成 `wrapper` 而不是 `train`，因为 `train` 实际上已经被替换成了 `wrapper`。这会让调试、日志、反射出错。

解决方法是给内层 `wrapper` 再加一个 `@functools.wraps(func)`：

```python
import functools

def timer(func):
    @functools.wraps(func)          # 把原函数的元信息复制到 wrapper
    def wrapper(*args, **kwargs):
        start = time.time()
        result = func(*args, **kwargs)
        print(f"{func.__name__} 耗时 {time.time() - start:.4f}s")
        return result
    return wrapper


@timer
def train():
    """train 的 docstring。"""
    pass

print(train.__name__)   # train（而非 wrapper）
print(train.__doc__)    # train 的 docstring.
```

> 写生产级装饰器时，`@functools.wraps(func)` 几乎是必加的。

## 6、多个装饰器叠加

多个装饰器可以从上到下堆叠，规则是：**装饰顺序从下往上，调用顺序从上往下**。

```python
@A
@B
def f(): ...
```

等价于：

```python
def f(): ...
f = A(B(f))      # 先用 B 包，再用 A 包
```

调用 `f()` 时，最外层的 A 先执行其前置逻辑，再进入 B 的前置逻辑，再执行原函数，再依次返回。可以理解为「洋葱模型」：

```text
A 前置 → B 前置 → 原函数 → B 后置 → A 后置
```

## 7、用类写装饰器

除了函数，类也可以做装饰器：`__init__` 接收被装饰函数，`__call__` 实现包装逻辑。

```python
class Timer:
    def __init__(self, func):
        self.func = func

    def __call__(self, *args, **kwargs):
        start = time.time()
        result = self.func(*args, **kwargs)
        print(f"{self.func.__name__} 耗时 {time.time() - start:.4f}s")
        return result


@Timer
def train():
    time.sleep(0.1)

train()            # 调用 train(...) 即调用 train.__call__(...)
```

类装饰器适合需要**保存状态**的场景（比如计数器、缓存）。

## 8、常见用法

### 8.1 注册（最经典）

装饰器最经典的用途之一是「注册」：把被装饰的函数登记到一个字典或列表里，供框架后续按名调用。[Py-Hooks](/blog/py-hooks/) 里的 hook 注册就是这种用法：

```python
handlers = {}

def register(name):
    def decorator(func):
        handlers[name] = func      # 登记到注册表
        return func
    return decorator


@register("greet")
def greet(name):
    print(f"hello {name}")


handlers["greet"]("tianyubai")     # hello tianyubai
```

FastAPI 的 `@app.get("/path")`、pytest 的 `@pytest.fixture` 都是同一套路。

### 8.2 缓存

标准库自带的 `functools.lru_cache` 就是一个装饰器，自动缓存函数返回值：

```python
from functools import lru_cache

@lru_cache(maxsize=128)
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)

print(fib(100))     # 瞬间出结果，因为重复子问题被缓存
```

### 8.3 日志 / 计时 / 权限校验

把横切关注点（cross-cutting concerns）从业务逻辑里剥离出来，是装饰器最擅长的：

```python
def login_required(func):
    @functools.wraps(func)
    def wrapper(user, *args, **kwargs):
        if not user.get("is_login"):
            raise PermissionError("请先登录")
        return func(user, *args, **kwargs)
    return wrapper
```

## 9、底层原理小结

把装饰器拆到最底层，其实只有两件事：

1. **函数是一等对象**，可以被传递、返回；
2. **`@deco` 是语法糖**，等价于 `func = deco(func)`。

所以装饰器并不是什么新机制，它就是「高阶函数 + 语法糖」。它和 [Callback](/blog/py-callback/)、[Py-Hooks](/blog/py-hooks/) 共享同一个底层能力——**把函数当对象传递，并在某个时机调用它**。三者的差异只在"谁主动、在什么时机"：

- **Callback**：你把函数交给别人，由别人在内部调用（强调调用方式）；
- **Hook**：框架在固定生命周期阶段去调用你注册的函数（强调插入位置）；
- **Decorator**：在函数定义时把它包装成增强版（强调包装增强）。

更深入的三者对比见 [机制反思](/blog/py-callback-hooks-decorators-summary/)。
