# Tasks: multi-service-console-platform

## 设计任务

- [x] 确认多服务平台采用 `services/*` + `console/*` 双表面
- [x] 确认每个服务采用 `marketing / system / shared`
- [x] 确认服务目录为统一单一来源

## 实现任务

- [x] 引入统一服务目录
- [x] 让首页、服务目录页、控制台平台页都使用该目录
- [x] 让 `acg` 成为完整 feature 范式
- [x] 让 `ddp` 也具备真实 system 数据链路
- [x] 让 `ddp` 具备至少两页 system 结构（总览/资源）
- [x] 将正式命名体系落地到 UI 表面与服务目录

## 验证任务

- [x] 验证首页、服务页、控制台首页都反映统一服务目录
- [x] 验证至少两个服务具备 `marketing + system` 结构
- [x] 验证 `cargo check` 通过
- [x] 验证 smoke 脚本可覆盖多服务平台关键链路
