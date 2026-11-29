# Token Weather

[English](README.md)

Token Weather 在 Codex 侧栏显示当前对话的上下文用量。Codex 写入 token 记录后，读数会自动更新，方便你在开始下一项任务前查看剩余空间。仓库也提供独立的预算计算器，可以用你输入的数字估算新任务所需的空间。

## 安装 Codex 侧栏

`main` 分支上的 Rust 桌面运行时是 **2.3.1**。已在 Apple 芯片 Mac 上通过测试，使用 ChatGPT 桌面端 `26.1120.50957` 和 Codex `0.171.0-alpha.13.2`。

安装 Rust 和 Cargo 后，在仓库根目录运行以下命令。请使用与桌面端共用同一本地配置的 Codex CLI。

```sh
cargo build --release --locked --manifest-path rust/token-weather-core/Cargo.toml
codex mcp add token_weather_context -- "$PWD/rust/token-weather-core/target/release/token-weather-core" mcp
```

新建一条本地 Codex 对话，请 Codex 打开 **Token Weather Context**，然后把工具结果展开到侧栏。等待首条用量记录时，面板会显示 **Waiting for a reading**。标准本地面板在可见时约每两秒检查一次新记录，重新可见时会立即检查。

如果使用自定义 Codex 配置，在 `mcp` 前加入 `--codex-home /absolute/path/to/profile`。本地预览和可选的交接草稿用法见 [Rust 运行时指南](rust/token-weather-core/README.md)。

## 看懂读数

- **Context window** 显示最近一次有记录请求的上下文占用估计，以及 Codex 报告的窗口大小。点击天气标签可展开五档刻度。
- **Token details** 可切换最近一次请求和整段对话的累计记录。Codex 提供配额数据时，面板也会显示独立的 5 小时、周配额与重置时间。
- **Growth per turn** 根据最近已完成的回合计算增长。取得经验证的自动压缩阈值且历史数据充足时，面板可以估算剩余的回合数。

**Last recorded reading** 表示当前显示的是较早的读数。**Reading offline** 表示面板请求失败，稍后会重试。如果出现 **Codex version unsupported**，请检查 Codex 版本是否与注册的运行时兼容。

## 试用预算计算器

用计算器估算新任务和预留输出需要多少空间。例如，参考上限为 100,000 tokens，已使用 65,000，预计任务增加 20,000，再预留 5,000 给输出，计划执行后还剩 10,000 tokens。

使用 Python 3.9 或更新版本启动演示，然后打开终端打印的本机地址。演示会载入示例数字，按 Ctrl+C 停止。

```sh
python3 -B mcp/demo/server.py --port 0
```

详细用法见[计算器演示](docs/DEMO.md)、[MCP 设置](docs/LOCAL-SETUP.md)和[自行部署指南](docs/SELF-HOSTING.md)。

## 下载与支持

| 版本 | 获取方式 |
| --- | --- |
| Rust 桌面版 2.3.1 | 按上方步骤从 `main` 构建。 |
| Rust 桌面版 2.1.6 | [Apple 芯片 Mac 安装包与校验文件](https://github.com/FeidaWang/Token-Weather/releases/tag/rust-v2.1.6) |
| Cloudflare 计算器 1.0.1 | [安装包与校验文件](https://github.com/FeidaWang/Token-Weather/releases/tag/v1.0.1) |

桌面运行时读取 Codex 选中对话的本地记录，默认将数字历史保存在内存中。预算计算器使用你输入的数字。详见[隐私政策](docs/PRIVACY.md)。

[报告问题](https://github.com/FeidaWang/Token-Weather/issues)时，请附上桌面端、Codex 和运行时版本，以及面板显示的状态。请勿在公开 Issue 中发布 API 密钥或私人对话记录。

由 Feida Wang（RSI AI）维护。[项目网站](https://feidawang.github.io/Token-Weather/) · [版本记录](docs/RELEASE-NOTES.md) · [参与贡献](CONTRIBUTING.md) · [MIT 许可证](LICENSE) · [插图署名](mcp/demo/assets/ATTRIBUTION.md)
