# Proposal: multi-service-console-platform

## Summary

将当前 UI 从“单服务官网 + 单控制台页”推进为“官网 + 控制台平台 + 多服务子系统”的统一形态，并把这种结构沉淀为后续新增服务时可复用的标准模式。

## Problem

在引入第二个服务后，项目已经不再适合继续按“单服务页面”思路扩展。当前更真实的形态是：

- 官网中有多个服务的 marketing 表面
- 控制台中有多个服务的操作面
- 每个服务的控制台本身会继续长成多页子系统

如果不把这种结构显式设计出来，后续会出现：

- 首页、服务页、控制台页重复维护服务信息
- 新服务的 marketing/system 组织方式不一致
- `pages/` 与 `features/` 的职责继续混杂
- 控制台平台入口与服务子控制台缺少统一语言

## Goals

- 明确多服务平台的 UI 结构
- 明确 `services/*` 与 `console/*` 的关系
- 明确每个服务 feature 内部采用 `marketing / system / shared` 模式
- 明确控制台平台首页的角色
- 给后续新增第三个、第四个服务提供可复制模板

## Non-goals

- 不在本 change 中补齐所有服务业务能力
- 不在本 change 中完成最终权限/租户模型
- 不在本 change 中设计最终导航、品牌或信息架构的全部细节

## Proposed Direction

采用以下结构：

```text
services/*  -> 服务介绍面
console/*   -> 控制台平台与服务子系统

features/<service>/
  marketing/
  system/
  shared/
```

并用统一服务目录作为：

- 首页服务能力展示来源
- 服务目录页来源
- 控制台平台首页来源

## Expected Outcome

- 项目结构能承受多个服务并行演进
- 新服务不需要重新发明官网页与控制台页结构
- 控制台平台开始具备真正的平台一致性
