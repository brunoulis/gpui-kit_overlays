---
title: FAQ
description: How GPUI Kit relates to Zed's GPUI, gpui-pre snapshots, and direct-GPUI macOS text rendering.
order: -13.5
---

# FAQ

## Is GPUI Kit a fork of Zed's GPUI?

No. GPUI Kit is a framework layered on top of GPUI, the UI framework from Zed
Industries. It adds `gpui-base`, `gpui-component` and `gpui-shell`; it does not
modify GPUI itself. GPUI Kit is developed by Longbridge and is not an official
Zed project.

## What are the `gpui-pre-*` crates?

They are unmodified snapshots of Zed's GPUI crates, published to crates.io under
the `gpui-pre` name because Zed does not publish GPUI there regularly. The
[Release GPUI](https://github.com/native-shell/publisher/blob/main/.github/workflows/gpui-pre.yml)
workflow publishes a fresh snapshot from Zed's repository every week, with Zed's
license and notices intact.

GPUI Kit pins one snapshot as its default backend (currently `{{gpui_pre_version}}`),
so `gpui-pre` is a package name for upstream GPUI, not a separate framework.
Most applications only list `gpui-kit` and never need to name `gpui-pre`
directly. A newer `gpui-pre` snapshot on crates.io does not by itself mean the
current `gpui-kit` release supports it.

## macOS text rendering for direct GPUI dependencies

:::note Skip if you depend on `gpui-kit`
`gpui-kit` already enables macOS text rendering. This section applies **only**
to applications that depend directly on `gpui-pre` without `gpui-kit`.
:::

On a direct GPUI dependency, enable the `font-kit` feature on
`gpui-pre-platform` (keeping both snapshot versions aligned), or macOS windows
will open without text:

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "={{gpui_pre_version}}" }
gpui_platform = { package = "gpui-pre-platform", version = "={{gpui_pre_version}}", features = ["font-kit"] }
```

Confirm on macOS with `cargo tree -e features -i gpui-pre-macos` and verify
`font-kit` appears. Do not add `features = ["font-kit"]` to `gpui` or
`gpui-kit`, and do not add these entries to a `gpui-kit` project.

## Will GPUI Kit be merged back into Zed's GPUI?

GPUI Kit is meant to be its own project built on GPUI, not a staging area for
Zed. There is no commitment to upstream GPUI Kit components into Zed's GPUI.
