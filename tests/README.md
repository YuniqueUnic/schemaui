# SchemaUI 测试

以下命令从仓库根目录运行。首次检出后，先初始化 Rust 工作区使用的渲染器子模块。

```bash
git submodule update --init -- vendor/mermaid-rs-renderer
```

## Rust 集成测试

`tests/ui_ast_regressions.rs` 检查 JSON Schema
到表单节点的转换，覆盖数字枚举、递归和嵌套数组、条件显示及多行文本。库测试使用
`tests/schemas/` 中的样例检查引用、默认值和布局。

```bash
cargo test --test ui_ast_regressions --locked
cargo test --workspace -F full --locked
```

## Cargo feature 组合

`tests/e2e/tests/test_features_matrix.py` 检查库和 CLI 的 Cargo feature
组合。`smoke` 编译常用组合，并检查缺少数据格式时的编译错误。`exhaustive`
还会遍历全部有效组合。脚本优先使用 `uv`，也支持已安装 pytest 的 Python 3。

```bash
./scripts/feature-matrix.sh smoke
./scripts/feature-matrix.sh exhaustive
```

## WinGet 打包

`tests/packaging/test_winget.py` 检查按发布标签重建清单，以及重试向 WinGet
社区仓库提交清单的流程。测试使用临时目录和模拟的发布数据，可用 Python
标准库运行。

```bash
python3 -m unittest discover -s tests/packaging
```

## Web 组件测试

Web 组件和会话操作的 Vitest 测试位于 `web/ui/src/`，Node.js 版本与 CI 的
`setup-node` 一致。

```bash
pnpm --dir web/ui install --frozen-lockfile
pnpm --dir web/ui test
```
