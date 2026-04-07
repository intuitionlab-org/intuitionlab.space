## MODIFIED Requirements

### Requirement: Console home summarizes service pulse
平台控制台首页 SHALL 为每个服务提供统一可扫描的状态摘要，至少包含服务状态、关键数量和下一步入口；在静态导出场景下，这些摘要必须在运行期回补当前状态。

#### Scenario: Service pulse reflects platform services
- **WHEN** 页面渲染控制台首页
- **THEN** 每个已注册服务都必须显示状态、关键数量和进入对应控制台的入口

#### Scenario: Console pulse hydrates after static export boot
- **WHEN** 控制台首页以静态导出形式启动且 live API 可达
- **THEN** 服务 pulse 必须在 hydration 后更新为当前 summary，而不是保留构建期占位状态
