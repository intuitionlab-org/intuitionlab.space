## 1. Foundation

- [x] 1.1 为 `web/` 引入 shadcn 所需的最小基础依赖、`components.json` 和 `cn` 工具
- [x] 1.2 在 `web/app/components/ui` 中建立标准 shadcn 风格的 `button / card / badge / alert`

## 2. Adoption

- [x] 2.1 调整首页，使其真实消费 shadcn `Button`、`Card`、`Badge`
- [x] 2.2 调整共享展示组件，使 `runtime-banner`、`feature-card`、`service-card`、`console-panel` 真实消费 shadcn 基础组件

## 3. Verification

- [x] 3.1 运行 `npm run lint:web`
- [x] 3.2 运行 `npm run build:web`
- [x] 3.3 确认 `build:web:desktop` 仍可通过

已验证：

- `npm run lint:web`
- `npm run build:web`
- `npm run build:web:desktop`
