## 1. OpenSpec Alignment

- [x] 1.1 编写 `css-architecture-quality-pass` 的 proposal、design、specs 与 tasks
- [x] 1.2 定义 `css-style-system` 对共享 surface 样式和 CSS 可维护性的要求

## 2. CSS Refactor

- [x] 2.1 在 `site.css` 中抽出基础 surface / empty state 语义
- [x] 2.2 收敛高频重复的 panel 样式声明，减少 magic repetition

## 3. Template Usage Cleanup

- [x] 3.1 将 ACG / DDP 服务页中的高频长类串替换为共享类
- [x] 3.2 保持当前视觉结果不回退

## 4. Verification

- [x] 4.1 运行 `cargo fmt` 与 `cargo check`
- [x] 4.2 运行 smoke 脚本，确认样式资源与页面主链路正常
