## Why

当前官网和服务页已经能表达结构，但还不够直接回答用户最核心的问题：我为什么现在应该关心这个、它帮我降低什么风险、我下一步具体能拿到什么结果。没有这层叙事，用户需要自己把“功能”翻译成“需求满足”。

## What Changes

- 在首页加入更明确的用户需求与价值叙事
- 在服务总览页加入需求地图和价值路径，而不只是服务目录
- 在 ACG / DDP 营销页加入“你可能遇到的问题”和“你最终拿到什么”的表达

## Capabilities

### New Capabilities

- `user-needs-experience`: 定义基于用户任务、风险和结果的页面叙事要求

### Modified Capabilities

None.

## Impact

- `crates/ui/src/pages/home.rs`
- `crates/ui/src/pages/services.rs`
- `crates/ui/src/features/acg/marketing/page.rs`
- `crates/ui/src/features/ddp/marketing/page.rs`
- `crates/ui/src/components/*`
- `crates/ui/assets/styles/features/*`
- `openspec/changes/user-needs-experience-narrative/*`
