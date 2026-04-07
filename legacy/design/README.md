# 设计资产

本目录现在只保留 **UI / 内容 / Token / 原型** 相关设计资产。

项目已切换到 **OpenSpec 范式** 进行架构设计与研发推进，因此：

- 运行时架构设计、工程设计、变更设计应进入 `openspec/`
- `design/` 不再作为架构设计的主目录
- 原有架构文档会逐步迁移并删除

当前架构设计权威来源：

- [`/workspace/ARCHITECTURE.md`](/workspace/ARCHITECTURE.md)
- [`/workspace/openspec/config.yaml`](/workspace/openspec/config.yaml)
- [`openspec/changes/project-foundation-architecture/design.md`](/workspace/openspec/changes/project-foundation-architecture/design.md)
- [`openspec/changes/project-foundation-architecture/proposal.md`](/workspace/openspec/changes/project-foundation-architecture/proposal.md)
- [`openspec/changes/project-foundation-architecture/tasks.md`](/workspace/openspec/changes/project-foundation-architecture/tasks.md)
- [`openspec/changes/formal-platform-cutover/design.md`](/workspace/openspec/changes/formal-platform-cutover/design.md)
- [`openspec/changes/formal-platform-cutover/proposal.md`](/workspace/openspec/changes/formal-platform-cutover/proposal.md)
- [`openspec/changes/formal-platform-cutover/tasks.md`](/workspace/openspec/changes/formal-platform-cutover/tasks.md)

## 内容

| 文件 | 用途 |
|------|------|
| **CONTEXT-FOR-DEV.md** | **容器内开发 / 新 Agent 入口**：设计资产位置、首项服务结论、全站共有能力、快速索引 |
| **tokens.toml** | 设计 Token：颜色、字阶、间距、圆角、动效曲线等，供实现（Dioxus/CSS）直接引用 |
| **ui-spec.md** | UI 规格：路由、布局、全局/页面组件、状态与动效，与原型行为一致 |
| **ui-content.md** | UI 内容规划：已确认服务（欺骗网络空间 + Loom）的概念、能力入口、信息架构与术语 |
| **official-site-content.md** | 官网内容设计：全站文案库与内容规范（品牌、首页、服务、洞察、术语），实现可直接引用 |
| **homepage-content.md** | 首页内容设计：各区块目的、主/副文案与可选变体、空状态、SEO、实现要点 |
| **README.md** | 本说明 |

## 与原型的关系

- **可交互原型**：`prototype/`（HTML/CSS/JS），入口 `prototype/index.html`。用于体验流程与视觉。
- **设计说明与首页规范**：根目录 `wireframe.html`，含站点结构及首页各区块设计意图。
- **Token**：`design/tokens.toml` 与 `prototype/shared.css` 中的 CSS 变量 / Tailwind 配置一致；实现时以 tokens.toml 为权威，样式以原型为准做像素级对齐。

## 实现时

- 路由与页面结构按 `ui-spec.md` 搭好后再填业务。
- 组件样式可对照 `prototype/*.html` 与 `prototype/shared.css`，Token 从 `tokens.toml` 读取或转为代码常量。
- 若涉及架构、接口边界、工程流程或 change 设计，转到 `openspec/`，不要继续写入 `design/`。
