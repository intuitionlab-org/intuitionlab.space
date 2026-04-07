## Why

当前正式 `web/` 前端几乎全部是英文文案，这与实际中文操作环境不匹配，也会让服务页、控制台和洞察页在国内场景下可读性明显不足。现在需要为正式前端建立中英双语支持，而不是继续把中文停留在后端数据样本里。

## What Changes

- 为正式 `web/` 建立中英双语 locale foundation，包括 locale provider、语言切换器和共享文案字典
- 让首页、服务页、控制台页、洞察页和共享组件真实消费双语文案
- 保持当前静态导出与桌面打包链路可用，不引入破坏 export 的路由级 i18n 依赖

## Capabilities

### New Capabilities
- `web-localization-support`: 定义正式 Web 前端的中英双语支持与切换能力

### Modified Capabilities
- `web-product-runtime`: 正式 Web 前端需要支持多语言文案与运行期语言切换

## Impact

- `web/lib/i18n.ts` 与 locale provider
- 导航、footer、banner、首页、服务页、控制台页和洞察页
- `build:web` 与 `build:web:desktop` 验证链
