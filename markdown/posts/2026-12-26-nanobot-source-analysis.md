---
title: 轻量 Agent 框架 nanobot 源码分析
date: 2026-12-26
tags: [AI, Agent, Python, 源码分析, nanobot]
description: 拆解轻量级个人 AI Agent 框架 nanobot 的整体架构，涵盖配置层、消息总线、JSONL 会话管理、定时任务、虚拟工具强制结构化输出与心跳保活机制。
cover_color: sky
cover_quote: 从配置层、消息总线到虚拟工具强结构输出与心跳保活，拆解轻量 Agent 框架 nanobot 的核心设计。
draft: false
---

## 项目结构

`nanobot` 的主要代码位于 `nanobot/` 目录下，通过各子模块完成配置加载、多渠道接入、消息分发与辅助调度，最终交由核心 `agent/` 处理：

```mermaid
graph LR
    CLI["CLI\ncli/commands.py"]
    CONFIG["配置层\nconfig/schema.py\nconfig/loader.py"]
    CHANNELS["渠道层\nchannels/\n+ bridge/"]
    BUS["消息总线\nbus/queue.py\nbus/events.py"]
    AGENT["Agent 核心\nagent/loop.py"]
    PROVIDERS["LLM 提供商\nproviders/"]
    AUX["辅助系统\ncron/ · heartbeat/"]

    CLI -->|读取| CONFIG
    CLI -->|启动| CHANNELS
    CLI -->|启动| AGENT
    CLI -->|启动| AUX

    CHANNELS -->|InboundMessage| BUS
    BUS -->|OutboundMessage| CHANNELS
    AUX -->|system 消息| BUS

    BUS -->|消费消息| AGENT
    AGENT -->|发布回复| BUS
    AGENT -->|chat 调用| PROVIDERS
    PROVIDERS -.->|LLMResponse| AGENT
```

下面按子模块依次梳理核心设计与实现思路。

## 配置与模板（`config/` & `templates/`）

### `config/schema.py`

该文件定义了各 channel 的配置类、Agent 配置（`AgentsConfig` 与 `AgentDefaults`）以及整个应用的顶层配置 `Config`。

`AgentConfig` 对 `AgentDefaults` 做了一层嵌套包装，主要出于四个考虑：

1. **职责分离**：`AgentDefaults` 定义默认模板，`AgentConfig` 作为整个 Agent 模块的容器；
2. **扩展性**：为后续支持多 Agent 配置文件（Profiles）预留空间；
3. **显式管理默认值**：通过 `config.agents.defaults.model` 访问时，能明确识别这是全局回退值；
4. **层级一致性**：让 `config.json` 结构更清晰，便于 Pydantic 进行局部校验和环境变量映射。

`AgentDefaults` 保存了构建 Agent 所需的基础参数（工作空间目录、模型型号、提供商、温度、token 限制等），初始化写入配置文件后，默认值会被配置文件覆盖。

顶层 `Config` 继承自 `pydantic-settings.BaseSettings`，除了集中声明全部组件配置外，还提供了 `get_provider`、`get_api_key` 等辅助方法。相比直接用 `os.environ` 读取配置，`BaseSettings` 原生支持类型检查、默认值管理与格式校验，常见查找优先级为：类定义默认值 → `.env` 文件 → 系统环境变量 → 实例化时显式传入参数。

### `templates/`

项目初始化时，`templates/` 下的 Markdown 模板文件会被复制到工作目录中，用于承载 Agent 的记忆、人设与规则：

| 文件 | 作用 |
| :--- | :--- |
| `memory/MEMORY.md` | 长期记忆：重要事实（姓名、时区、偏好等） |
| `memory/HISTORY.md` | 历史记录：过往可检索的对话摘要 |
| `sessions/` | 会话记录存储目录 |
| `skills/` | 扩展 skill 的定义与用法（天气、提醒等） |
| `AGENTS.md` | Agent 的核心行为准则 |
| `HEARTBEAT.md` | 定期检查任务列表（每 30 分钟检查一次） |
| `SOUL.md` | Agent 的人设（性格、沟通风格、价值观） |
| `TOOLS.md` | 工具使用说明与安全边界 |
| `USER.md` | 用户个人资料与偏好设置 |

## 消息总线（`bus/`）

`bus/` 负责统一输入输出消息格式，并通过异步队列完成渠道层与 Agent 核心之间的解耦。

### `events.py`

定义了 `InboundMessage` 和 `OutboundMessage`，核心字段包括：

- `channel`：消息来源渠道（如 Telegram、Email 等）；
- `content`：消息正文；
- `metadata`：附带的额外元数据。

其中 `InboundMessage` 通过 `@property` 暴露了 `session_key`，将 `self.channel` 与 `self.chat_id` 组合成唯一会话标识，供下游会话管理统一索引。

### `queue.py`

`MessageBus` 内部维护了两条异步队列，分别承载 `InboundMessage` 和 `OutboundMessage`，对外通过发布与消费接口完成异步收发。

## 会话管理（`sessions/`）

该目录下只有 `manager.py`，包含 `Session` 和 `SessionManager` 两个类。

### `Session`

`nanobot` 采用 JSONL 作为底层持久化格式，每个会话以 `channel + chat_id` 区分，顺序记录完整对话历史，并提供基本的追加、查找与清理能力。对于面向个人使用的轻量级项目，JSONL 简洁、直观且易于排查。

### `SessionManager`

核心关注三个方法：

- **`get_or_create()`**：使用标准的 `channel:chat_id` 作为 `session_key`，优先查内存缓存 `_cache`，未命中再读磁盘，仍不存在则新建并立即写入内存缓存，提升读写效率。
- **`save()`**：JSONL 首行保存会话元数据，第二行起顺序记录对话消息。保存时采用整文件覆盖写入，逻辑简单可靠。
- **`invalidate()`**：将指定会话从内存缓存 `SessionManager._cache`（`dict[str, Session]`）中移除。

## 定时任务（`cron/`）

包含 `types.py` 和 `service.py` 两个文件。在 `types.py` 中通过几个 dataclass 组合出完整的定时任务模型：

- **`CronStore`**：纯数据结构，负责在内存中持有任务集合，磁盘持久化逻辑由 `service.py` 负责；
- **`CronJob`**：封装单个定时任务，核心由 `schedule: CronSchedule`、`payload: CronPayload`、`state: CronJobState` 组成；
- **`CronSchedule`**：描述触发方式与时间规划（如 `at` 单次执行、周期执行与 cron 表达式等）。

## 心跳服务（`heartbeat/`）

`heartbeat/` 负责定期唤醒 Agent 检查待办任务，内部包含了两个值得单独拆解的工程实践：

1. 如何利用虚拟工具定义强制 LLM 输出强结构化 JSON？
2. 如何在异步程序中以固定间隔安全运行后台保活服务？

### 1. 用虚拟工具定义限制 LLM 输出格式

Tool Calling 协议是 LLM 原生支持的「强类型」输出接口。虚拟工具的思路是把 JSON Schema 作为工具参数约束传给 LLM——服务端并不需要真正执行这个工具，只需要读取模型返回的 `arguments` 即可。

**为什么不直接靠 Prompt 要求输出 JSON？**

自由文本模式下，LLM 常会出现多余的 Markdown 代码块包裹、字段名拼写偏差、类型漂移或在 JSON 前后夹带解释文字，导致下游必须写大量防御性清洗逻辑。

**三步实现方式：**

**第一步：定义虚拟工具 Schema**

```python
ANALYSIS_TOOL = [
    {
        "type": "function",
        "function": {
            "name": "report_analysis",
            "description": "Report the analysis result of the given text.",
            "parameters": {
                "type": "object",
                "properties": {
                    "sentiment": {
                        "type": "string",
                        "enum": ["positive", "negative", "neutral", "mixed"],
                        "description": "Overall sentiment of the text.",
                    },
                    "urgent_tasks": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "List of urgent tasks mentioned.",
                    },
                },
                "required": ["sentiment", "urgent_tasks"],
            },
        },
    }
]
```

**第二步：发起请求时传入工具并锁定 `tool_choice`**

```python
response = client.chat.completions.create(
    model=MODEL,
    messages=[
        {"role": "system", "content": "你是一个任务分析助手。请调用工具汇报你的分析结果。"},
        {"role": "user", "content": f"分析以下文本：\n\n{TEXT_TO_ANALYZE}"},
    ],
    tools=ANALYSIS_TOOL,
    tool_choice="required",  # 强制 LLM 必须调用工具，不能输出自由文本
)
```

`tool_choice` 的三种控制强度：

| 值 | 效果 |
| :--- | :--- |
| `"auto"`（默认） | LLM 自行决定是否调用工具 |
| `"required"` | 必须调用任意一个已提供的工具 |
| `{"type": "function", "function": {"name": "xxx"}}` | 必须调用指定名称的工具（最严格） |

**第三步：直接读取 `arguments`**

```python
tool_call = message.tool_calls[0]
args: dict = json.loads(tool_call.function.arguments)

print(f"情绪:     {args['sentiment']}")
print(f"紧急任务: {args['urgent_tasks']}")
print(f"最早截止: {args.get('deadline', '未提及')}")
```

**Schema 设计要点：**

- 协议固定骨架不可修改：`"type": "function"`、`"function"` 包裹层、`parameters.type: "object"`、`properties`、`required`。
- 其余字段均按业务自由定义：`name` 需与强制指定的工具名一致；`description` 面向 LLM 语义提示（建议写得准确清晰）；`properties` 内每个字段可配置 `type`（`string` / `integer` / `number` / `boolean` / `array` / `object`）、`enum`、`description` 和 `items`（数组必填）。

### 2. 异步后台定时服务的保活设计

`HeartbeatService` 的保活机制分为三个层面：

**第一层：后台任务挂载**

在 `start()` 中通过 `self._task = asyncio.create_task(self._run_loop())` 将心跳循环交给 Python 事件循环托管，在后台独立并发运行，既不需要调用方 `await`，也不会阻塞主流程。

**第二层：双重防护循环**

`_run_loop()` 使用 `while self._running` 维持周期运行，并对异常做隔离：

```python
try:
    ...  # 心跳检查逻辑
except asyncio.CancelledError:
    break
except Exception as e:
    logger.error("Heartbeat error: {}", e)
```

单次执行出错（如 LLM 超时）只会记录日志，不会让整个心跳服务崩溃；只有显式调用 `stop()` 置位 `_running = False` 或触发 `CancelledError` 时才会退出。

**第三层：与 `gateway` 进程绑定生命周期**

在 CLI 入口 `gateway()` 的 `run()` 中统一启动和回收：

```python
async def run():
    try:
        await cron.start()
        await heartbeat.start()
        await asyncio.gather(
            agent.run(),
            channels.start_all(),
        )
    except KeyboardInterrupt:
        console.print("\nShutting down...")
    finally:
        await agent.close_mcp()
        heartbeat.stop()
        cron.stop()
        agent.stop()
        await channels.stop_all()
```

总结各层机制的设计模式：

| 机制 | 作用 | 设计模式 |
| :--- | :--- | :--- |
| `asyncio.create_task` | 脱离调用方，在事件循环后台并发运行 | Fire-and-forget 异步任务 |
| `while self._running` | 无限循环保证周期性执行 | 守护循环模式 |
| `except Exception` 吞噬 | 单次 tick 失败不影响后续运行 | 弹性容错（Fault Isolation） |
| `CancelledError` 唯一出口 | 只接受显式终止信号 | 受控关闭（Graceful Shutdown） |
| `_running` 标志位 | 避免重复启动，管理运行状态 | Guard flag |
