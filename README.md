# Negs Windows 简体中文社区版

**非官方 Windows x64 简中便携版 · Unofficial Windows x64 Simplified Chinese portable edition**

## 使用

完整解压便携 ZIP，双击 `Negs.exe`。保留同目录的计算程序和 `data` 文件夹。默认使用简体中文，可在设置中切换英文，重启后生效。

若提示缺少 VCRUNTIME140、MSVCP140 等运行库，请从 Microsoft 官方安装 Visual C++ 2015–2022 Redistributable x64，然后重新启动程序。参见 [Microsoft 运行库说明](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist)。

本次不发布 Web 版，源码不附网页示例照片。测试照片不包含在发行包中。

## Usage

Extract the entire portable ZIP and open `Negs.exe`. Keep the helper executables and `data` folder alongside it. Simplified Chinese is the default. Switch to English in Settings and restart to apply the change.

If Windows reports missing VCRUNTIME140 or MSVCP140, install the Microsoft Visual C++ 2015–2022 Redistributable x64 from [Microsoft](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist), then restart the application.

This release excludes the web sample photographs and does not include a web release.

## 来源与许可 · Credits and license

基于 [Negs 上游项目](https://github.com/noahhaasis/negs) 0.21.0，基线 `74d3d19c3320dca9ceacbefccf200e73ccdd8eda`。Windows 简体中文修改基于 `594269748a2b19daa523a6303869db88c906e6bb`。

Based on [Negs upstream](https://github.com/noahhaasis/negs) 0.21.0. Original authors and contributors retain credit. See [upstream documentation and credits](README.upstream.md), [中文文档](README.zh-CN.md), [GPL-3.0](LICENSE), and the license notices in `data` and `vendor`.

## 构建 · Build

在 x64 MSVC 和 Windows SDK 环境中设置 `NEGS_ZH_CN_EDITION=1`，运行 `windows/package.ps1 -Arch x64`。使用仓库内锁文件和上游打包脚本。

In an x64 MSVC and Windows SDK environment, set `NEGS_ZH_CN_EDITION=1` and run `windows/package.ps1 -Arch x64` to build the portable archive.
