---
title: FAQ
description: GPUI Kit 与 Zed GPUI、gpui-pre 快照以及直接依赖 GPUI 时的 macOS 文字渲染说明。
order: -13.5
---

# FAQ

## GPUI Kit 是 Zed GPUI 的 fork 吗？

不是。GPUI Kit 是构建在 GPUI（Zed Industries 的 UI 框架）之上的框架，提供
`gpui-base`、`gpui-component` 和 `gpui-shell`，不修改 GPUI 本身。GPUI Kit 由
Longbridge 开发，不是 Zed 官方项目。

## `gpui-pre-*` 包是什么？

它们是 Zed GPUI crate 的原样快照。由于 Zed 不定期向 crates.io 发布 GPUI，这些快照以
`gpui-pre` 名称发布。[Release GPUI](https://github.com/native-shell/publisher/blob/main/.github/workflows/gpui-pre.yml)
工作流每周从 Zed 仓库发布一次新快照，并保留 Zed 的许可证与声明。

GPUI Kit 固定使用其中一个快照作为默认后端（当前为 `{{gpui_pre_version}}`），所以
`gpui-pre` 只是上游 GPUI 的包名，不是另一个框架。常规应用只需依赖 `gpui-kit`，无需直接引用
`gpui-pre`；crates.io 上出现更新的 `gpui-pre` 快照，并不代表当前 `gpui-kit` 版本已支持它。

## 直接依赖 GPUI 时的 macOS 文字渲染：`font-kit`

:::note 使用 `gpui-kit` 可直接跳过
`gpui-kit` 已默认启用 macOS 文字渲染。本节**仅适用于**不经过 `gpui-kit`、直接依赖 `gpui-pre` 的应用。
:::

直接依赖 GPUI 时，请在 `gpui-pre-platform` 上开启 `font-kit`（并保持两个快照版本一致），否则 macOS 窗口会打开但不显示文字：

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "={{gpui_pre_version}}" }
gpui_platform = { package = "gpui-pre-platform", version = "={{gpui_pre_version}}", features = ["font-kit"] }
```

可在 macOS 运行 `cargo tree -e features -i gpui-pre-macos` 确认列表中包含 `font-kit`。不要把 `features = ["font-kit"]` 加到 `gpui` 或 `gpui-kit` 上，也不要在 `gpui-kit` 项目中加入上述配置。

## GPUI Kit 会合并回 Zed 的 GPUI 吗？

GPUI Kit 是构建在 GPUI 之上的独立项目，不是 Zed 的预备分支。但不承诺把 GPUI Kit 组件合并进 Zed 的 GPUI。
