# 给容器内开发 / Agent 的 UI 上下文

本文档汇总「在容器外完成的 UI 设计与内容规划」的结论，供在容器内开发时快速对齐。设计资产均在仓库内，无需依赖对话历史。

---

## 1. 设计资产位置

| 路径 | 用途 |
|------|------|
| **design/** | 设计规范与内容规划 |
| **openspec/** | 架构设计、change 设计与研发工件 |
| **design/tokens.toml** | 设计 Token（色、字、间距、动效） |
| **design/tokens.css** | 同上，CSS 变量形式 |
| **design/ui-spec.md** | 路由、布局、组件规格（与原型一致） |
| **design/ui-content.md** | 概念与信息架构：已确认服务、能力入口、术语 |
| **design/official-site-content.md** | 官网全站文案库：各页标题、描述、链接文字、占位示例、术语表（实现时直接引用） |
| **design/README.md** | design 目录说明（仅 UI / 内容 / 原型） |
| **openspec/README.md** | OpenSpec 入口说明 |
| **ARCHITECTURE.md** | 长期稳定的架构总纲 |
| **prototype/** | 可交互 HTML 原型，入口 `prototype/index.html` |
| **prototype/shared.css** | 原型共享样式（与 tokens 对齐） |
| **prototype/chat.js** | AI 聊天框逻辑（页面内嵌、mock 响应） |
| **wireframe.html** | 首页设计说明与站点结构（含设计意图） |

实现当前前端页面/组件时，以 **design/ui-spec.md** 与 **design/tokens.toml**（或 tokens.css）为准；视觉与交互细节对照 **prototype/** 与 **wireframe.html**。涉及长期架构时，以 **ARCHITECTURE.md** 为准；涉及变更设计、接口边界与研发工件时，以 **openspec/** 为准。

---

## 2. 已确认的首项服务：欺骗网络空间 + Loom

- **欺骗网络空间**：由大量欺骗性服务（概念上为蜜罐）构成的网络空间。
- **Loom**：开源 agent，能将**未授权访问代理到任意目的**；可注册到欺骗网络空间，使用其中欺骗性服务作为资源池。
- **用户在平台内可做**：为 Loom 配置代理目标、接收 Loom 日志并分析、查看欺骗网络基于代理流量产出的分析结果（可选：资源池概览）。

详细概念、能力入口、信息架构与术语见 **design/ui-content.md**。路由与页面结构见 **design/ui-spec.md**（含 `/services`、`/services/deception` 等）。

---

## 3. 全站共有能力

- **导航**：首页 | 服务 | 洞察 | 联系；当前页高亮。
- **AI 聊天框**：仅服务页，右侧栏（Cursor 式，固定宽约 380px）；中间栏为服务描述，可随聊天切换视图（如「展示服务能力」→ 中间区显示服务能力卡片）；首页仅链接「在服务页与 AI 对话 →」。原型为 mock，实现需接 LLM 与工具调用。
- **布局**：内容 max-width 860px，gutter 32px；Nav + 主内容 + Footer。

---

## 4. 与架构的关系

- 长期正式架构以根目录 **ARCHITECTURE.md** 为准。
- 当前仓库存在 **Dioxus** UI 作为可运行的过渡实现与探索资产。
- 路由、状态、渲染策略按 `openspec/` 中的架构与 change 设计执行；视觉与内容按本目录及 prototype 执行。
- 新增页面或服务时，建议同步更新 **design/ui-spec.md** 与 **design/ui-content.md**，保持「设计侧」与「实现侧」一致。

---

## 5. 快速入口

- 要看「有哪些页面、哪些组件」→ **design/ui-spec.md**
- 要看「第一个服务在讲什么、用户能做什么」→ **design/ui-content.md**
- 要看「每页具体写什么字、用什么文案」→ **design/official-site-content.md**
- 要看「首页各区块目的、文案变体、空状态、SEO」→ **design/homepage-content.md**
- 要看「颜色、字号、间距」→ **design/tokens.toml** 或 **design/tokens.css**
- 要看「长什么样、怎么交互」→ 打开 **prototype/index.html** 或 **wireframe.html**
- 要看「长期架构总纲」→ **ARCHITECTURE.md**
- 要看「架构设计 / change 设计 / 研发工件」→ **openspec/**
