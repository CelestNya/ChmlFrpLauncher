# Arch Linux 打包

本目录把本 fork 的 Linux 分支打成 Arch 系发行版可直接安装的 `.pkg.tar.zst`。

## 安装

从 [Releases](https://github.com/CelestNya/ChmlFrpLauncher/releases) 下载 `arch-v*` 前缀的
release 里的 `chmlfrp-launcher-*.pkg.tar.zst`，然后：

```bash
sudo pacman -U chmlfrp-launcher-*.pkg.tar.zst
```

卸载（保留用户数据 `~/.local/share/net.chmlfrp.launcher`）：

```bash
sudo pacman -Rns chmlfrp-launcher
```

## 本地构建

Arch 包使用公开的 `fatedier/frp` v0.72.0 构建并静态链接 FRP 核心，不需要
`CHMLFRP_SOURCE_TOKEN`。本地构建时先准备同版本源码和 dashboard：

```bash
git clone --depth 1 --branch v0.72.0 https://github.com/fatedier/frp.git /tmp/frp-v0.72.0
(cd /tmp/frp-v0.72.0/web && npm ci && npm run build --workspace frpc)
cd packaging/arch
CHMLFRP_SOURCE_DIR=/tmp/frp-v0.72.0 makepkg -si
```

默认跟随本仓库 `feat/linux-native-wayland-arch` 分支的最新提交，符合「镜像包
跟着上游走」的定位。要复现某个历史包，锁定提交：

```bash
_commit=<sha> makepkg -si
```

打本地工作树（含未提交改动）时用：

```bash
_repo="file://$(git rev-parse --show-toplevel)" \
_commit="$(git rev-parse HEAD)" \
makepkg -si
```

## 与上游桌面版的差异

都是 Linux 适配，不含产品行为改变：

| 改动 | 原因 |
| --- | --- |
| Wayland + NVIDIA 时设 `__NV_DISABLE_EXPLICIT_SYNC=1` | NVIDIA 的 EGL-Wayland 实现了 `wp_linux_drm_syncobj_v1` 却从不调 `set_acquire_point`，KWin 据此按协议报 `Error 71` 断连。关掉显式同步即可，DMA-BUF 零拷贝保留。仅在该组合下生效，对 Intel/AMD 无副作用。 |
| CSP `img-src` 增加 `https:` | 头像由 `https://q.qlogo.cn` 提供，原策略只有 `'self' asset: http://asset.localhost blob: data:`，头像被 CSP 直接拦掉，只能看到 fallback。仅放宽图片指令，脚本/连接/对象/框架指令保持收紧。 |
| 头像 URL 改写 `spec` 为 100 | WebKitGTK 的 `<img>` 在 16 倍降采样下滤波不足，细线条被采成暗噪点（暗像素约 1.9%）。改成让服务端直接返回 100px 小图后降到 1.25%。只改 URL 参数，不动格式、不做本地像素处理、不绕过浏览器缓存。 |
| `bundle.category = Network` | 元数据补齐，Windows/macOS 的安装器分组也一并受益。 |

## 打包相关的坑（别踩第二遍）

* **必须 `!lto`**。makepkg 默认把 `-flto=auto` 塞进 `CFLAGS`，cc-rs 会把它传给
  ring 自带的 C/汇编源码，生成 LTO IR 后 `rust-lld` 无法解析，链接期炸成一片
  `undefined symbol: ring_core_0_17_14__*`。
* **FRP 核心**：构建时从 ChmlFrp 源码生成静态库并链接进启动器；运行时不需要
  单独的 `frpc` 文件或额外的资源目录。
* **依赖名**：Arch 没有独立的 `cargo` 包，`cargo`/`rustc` 由 `rust` 提供；
  `rustup` 是另一个包。makedepends 写 `rust`。
* **架构**：CI 当前发布 `x86_64` 包；FRP 核心在构建时从源码编译，不依赖预编译的
  `frpc` 架构包。
* **不能用 ubuntu runner 交叉构建**。产物要链接 Arch 的 glibc / webkit2gtk-4.1，
  在 Ubuntu 上打出来的二进制 soname 与符号版本都对不上，装上去直接起不来。
  CI 因此跑在 `archlinux:base-devel` 容器里。

## CI

`.github/workflows/arch-build.yml`：

* push `arch-v*` tag → 构建 + 发 prerelease（prerelease 是为了不顶掉 fnOS 侧的
  Latest）。
* `workflow_dispatch` → 只构建并上传 artifact，不发布。

`.github/workflows/arch-upstream-follow.yml`：每天把上游 `develop` 合进
`feat/linux-native-wayland-arch`，冲突则失败退出、不推送；合并成功后 dispatch
一次 `arch-build.yml` 做构建验证。**不自动发 release** —— 发版仍靠手动打
`arch-v*` tag。

> 这两个文件在 `main` 上也有一份。GitHub 的 `schedule` 与 `workflow_dispatch`
> 只认**默认分支**上的 workflow 文件，放在 feature 分支上永远触发不到。
> main 上的副本只作入口，构建仍然 checkout `feat/linux-native-wayland-arch`。
