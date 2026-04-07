# Design: official-site-gateway-service

## 1. 设计决议

本 change 采用“官网 + 控制面”的交付方式。

说明：change 名称保留历史命名；当前规范内部标识已经统一为 `acg`。

核心决议：

1. 官网的核心服务切换为“应用控制网关服务”
2. 网关配置能力通过 `core` 提供
3. 网关控制面通过 `api` 暴露
4. `ui` 通过 `api` 完成配置创建与展示
5. 真实应用控制网关在本项目之外，本项目只提供配置管理能力

## 2. 业务对象

本 change 引入一个最小业务对象：

- `AcgConfig`

建议字段：

- `id`
- `name`
- `slug`
- `upstream_base_url`
- `strip_prefix`
- `created_at`

其中：

- `slug` 用于作为网关配置的稳定接入标识
- `upstream_base_url` 是用户要交给真实网关系统的上游地址
- `strip_prefix` 是用户要交给真实网关系统的路径策略

## 3. 分层落点

### core

负责：

- `AcgConfig` 模型
- 网关配置的存取与校验
- 创建、列出、读取等用例

### api

负责：

- 创建网关配置
- 列出网关配置
- 读取单个网关配置

这些接口使用当前 Dioxus fullstack server functions 暴露为标准 HTTP 合约。

### ui

负责：

- 首页与服务页的服务表达
- `/services/acg` 页面
- `/console` 作为控制台平台入口
- `/console/acg` 页面
- `/console/acg/configs` 页面
- 配置表单
- 已创建网关列表与使用说明

## 4. 交付范围

### 4.1 官网

- 首页明确展示“应用控制网关服务”
- 服务总览页加入“应用控制网关”
- 新增服务详情页 `/services/acg`
- 服务详情页提供进入控制台的明确入口

### 4.2 控制面

最小表单支持：

- 网关名称
- 路由标识 slug
- 上游地址
- 是否剥离前缀

页面应展示：

- 已创建网关
- 关键配置字段
- 如何交给真实网关系统使用

控制面入口：

- `/console`
- `/console/acg`
- `/console/acg/configs`

### 4.3 代理能力

本 change 不实现真实代理转发。

本 change 提供的是：

- 网关配置建模
- 网关配置创建与读取
- 网关配置展示与使用说明

真实应用控制网关在本项目之外，负责读取这些配置并处理具体业务流量。

## 5. 当前阶段的允许简化

- 配置保存在进程内 backend state 中即可
- 不做登录态与租户隔离
- 不做真实代理转发
- 不做复杂 header / path 改写执行逻辑

## 6. 验证标准

本 change 完成后，应满足：

1. 首页和服务页能清楚表达“应用控制网关服务”
2. 用户可在 `/services/acg` 创建一条网关配置
3. 页面能展示该配置的关键管理信息
4. `cargo check` 通过
