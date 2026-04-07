# React Client Example

这是一个**独立的 React client 示例**，不嵌在 Dioxus UI 内。

它的目标是演示：

- `ui` 可以由 React 实现
- React client 可以直接消费当前 `api` 暴露的 `/api/*` 合约
- backend / api 不需要因为 UI 技术变化而改变

## Run

1. 启动后端：

```bash
cargo run -p intuitionlab-ui
```

默认后端地址：

```text
http://127.0.0.1:8080
```

2. 用任意静态文件服务器打开本目录，例如：

```bash
cd examples/react-client
python3 -m http.server 4173
```

3. 浏览器访问：

```text
http://127.0.0.1:4173
```

页面会默认请求：

```text
http://127.0.0.1:8080/api/insights
```

你也可以在页面顶部修改 API Base。

## Scope

该示例是：

- 独立 React UI
- 直接消费现有 `/api/*` 合约

该示例不是：

- Dioxus 页面内嵌 React
- React 打包工程
- React 对 backend 的完整替代实现
