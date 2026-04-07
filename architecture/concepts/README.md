# 概念架构当前成果

这个目录现在只保留当前正式成果。

## 当前正式成果

- [`graph.surql`](/workspace/architecture/concepts/graph.surql)

这是当前概念架构的正式结构化存储与种子文件。

它已经承接了：

- 主链层：
  - 物理层
  - 链路层
  - 网络层
  - 传输层
  - 应用层
  - 业务层
  - 交互层
  - 场景层
  - 规范层
  - 治理层
- 结构语法：
  - 层
  - 面
  - 点
  - 属性
- 语法规则与区分规则
- 各层关键属性模式
- 应用层点子类型
- 全局边界规则
- 关系类型层
- 面实例层
- 点实例层
- 属性值样本
- STIX 复用概念
- STIX 观测/命中样本

## 当前事实来源

当前关于概念架构，应按下面顺序理解：

1. [`graph.surql`](/workspace/architecture/concepts/graph.surql)
2. `/concepts` 页面作为该结构化存储的浏览视图
3. `research/internet-exposure-governance/` 下仍保留的说明性研究文档

换句话说：

- `graph.surql` 是当前正式设计
- 页面是它的视图
- 研究文档是解释材料

## 当前页面能力

当前 `/concepts` 页面已经提供：

- 主链总览
- 局部关系图
- 概念目录浏览
- 实例链模式
- 边类型筛选

页面当前刻意区分：

- 主链 overview
- catalog 细粒度对象

也就是说：

- `研究入口`
- `结构语法`

仍然保留在目录中，
但不再放进主链图区。

## 已删除的中间产物

下面这些已经不再保留在仓库中：

- 早期 `model.yaml` 中间主存储尝试
- `surrealql-gap-checklist.md` 中间补齐清单
- 包含 `Entry / Target / Contact / Control / Signal / Interpretation` 的早期概念切分稿
- 包含 `价值层` 的旧总图与旧层探索稿

## 当前不建议再做的事

- 不要再恢复 `D2` 作为主入口
- 不要再把 `Entry / Target / Contact / Control / Signal / Interpretation` 当当前主描述语言
- 不要再把 `价值层` 放回当前正式主链

## 当前建议的后续方向

如果继续推进，优先级更高的是：

1. 继续补实例链与样本链
2. 让 catalog 与 URL 状态联动
3. 为关系类型和样本链提供更强的浏览视图

而不是再引入新的上层概念树。
