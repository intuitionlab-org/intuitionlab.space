# Skills

本文件定义本仓库工作流使用的单步技能。

这里的 `skill` 是项目自己的中间层概念，用来把用户命令和底层 OpenSpec skill 解耦。

## 技能注册表

| 技能名 | 用途 | 落地工具 |
| --- | --- | --- |
| `explore` | 只探索，不实现 | `openspec-explore` |
| `fast-design` | 快速生成初始工件草案 | `openspec-propose` |
| `start-design` | 建立 change，后续逐步补齐工件 | `openspec-new-change` |
| `continue-design` | 为当前 change 创建下一个必要工件 | `openspec-continue-change` |
| `implement` | 按当前 change 的任务实施 | `openspec-apply-change` |
| `verify` | 验证当前 change 的实现 | `openspec-verify-change` |
| `sync` | 同步当前 change 的规格变化 | `openspec-sync-specs` |
| `archive` | 归档当前 change | `openspec-archive-change` |

## 技能说明

### `explore`

- 只探索，不实现。
- 输出应覆盖：目标、非目标、当前实现、影响范围、风险、建议的 `change` 名称、后续更适合哪个设计入口。

### `fast-design`

- 使用前应已有足够探索结果；如果没有，先补探索。
- 目标是快速生成 proposal / design / tasks 草案。

### `start-design`

- 使用前应已有足够探索结果；如果没有，先补轻量探索。
- 创建 `change` 后，不直接实现。

### `continue-design`

- 目标是为一个明确的 `change` 创建下一个必要工件。
- 不依赖隐藏上下文猜测目标。

### `implement`

- 目标是对一个明确的 `change` 执行实现。
- 只有在 proposal / design / tasks 足够时才能执行。

### `verify`

- 目标是验证一个明确的 `change`。
- 用于确认实现是否正确、任务是否完成、是否存在足够证据支持进入同步或归档。

### `sync`

- 目标是同步一个明确的 `change` 的规格变化。
- 只在验证通过后执行。

### `archive`

- 目标是归档一个明确的 `change`。
- 只在实现完成、验证通过、需要同步的规格已同步后执行。

## 名称说明

- 实际底层 skill 名称是 `openspec-propose`，不是 `openspec-protose`
- 实际底层 skill 名称是 `openspec-sync-specs`，不是 `openspec-sync-spec`
