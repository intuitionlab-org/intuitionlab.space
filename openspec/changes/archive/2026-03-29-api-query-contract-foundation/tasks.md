## 1. Shared API Contract

- [x] 1.1 在 `crates/api` 中定义共享 collection query DTO、pagination metadata 和 collection response envelope
- [x] 1.2 为 ACG、DDP 等列表场景定义第一批类型化筛选 DTO，并补充序列化/校验约束
- [x] 1.3 让 collection query 的非法分页、排序和筛选输入统一映射到正式 `ApiErrorEnvelope`

## 2. HTTP Carrier Rollout

- [x] 2.1 调整 `crates/http` 的 ACG 列表接口，使其接受共享 query contract 并返回 collection envelope
- [x] 2.2 调整 `crates/http` 的 DDP 列表接口，使其接受共享 query contract 并返回 collection envelope
- [x] 2.3 调整 `crates/http` 的 insights 列表接口，使其与正式 collection contract 保持一致

## 3. Web Consumer Adoption

- [x] 3.1 更新 `web/lib` 中的 API 调用与类型，使前端消费共享 collection envelope
- [x] 3.2 更新受影响的服务页/控制台页，使其通过显式 query state 驱动分页、筛选和 summary 展示

## 4. Verification

- [x] 4.1 为列表 query 参数、validation envelope 和 collection response shape 补充 HTTP 集成测试
- [x] 4.2 扩展 smoke 或前端回归检查，覆盖正式列表接口的新 contract

当前已验证：

- `npm run test:http`
- `npm run check:platform`
- `npm run smoke:api:lowmem`
- `npm run build:web`
- `npm run build:web:desktop`

当前结果：

- 服务页与控制台页已通过客户端 query-state 组件消费正式 collection contract
- 常规 Web 构建与 desktop 静态导出均已保持可用
