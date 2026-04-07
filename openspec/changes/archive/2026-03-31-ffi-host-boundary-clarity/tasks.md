## 1. OpenSpec Alignment

- [x] 1.1 编写 `ffi-host-boundary-clarity` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `ffi-host-boundary` 对命名、兼容性和最小能力面的要求

## 2. FFI Surface Cleanup

- [x] 2.1 在实现和头文件中增加更清晰的 backend handle 别名
- [x] 2.2 保留 `start/stop` 兼容，不改变当前调用面行为

## 3. Documentation

- [x] 3.1 更新头文件说明，强调 backend handle 是主概念
- [x] 3.2 更新 README，使 FFI 的最小公开面与宿主层定位一致

## 4. Verification

- [x] 4.1 运行 `cargo check`
- [x] 4.2 确认头文件声明与 Rust 导出一致
