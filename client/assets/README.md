> AI 生成

# 字体与图标

iced 在 WebAssembly 中不读取浏览器系统字体。客户端由 `src/main.rs` 载入下列字体。

- `Carlito-Regular.ttf` 用于拉丁文字及数字。
- `DroidSansFallbackFull.ttf` 取自系统 `google-droid-sans-fonts` 包，依 Apache License 2.0 授权。保留完整字库，供用户自定名称与笔记回退显示。
- `TrainSans-Bold.ttf` 取自 Noto Sans CJK SC 可变字体。以 FontTools 取字重 `700`，仅留界面用字、常见训练用字及 ASCII，并改名为 Train Sans。许可见 [TrainSans-OFL.txt](TrainSans-OFL.txt)。

`mark.svg` 为客户端标志，`icon-192.png` 与 `icon-512.png` 供安装至主屏时使用。
`dumbbell.svg` 用于登录及空白页插图。其余图标置于 `icons/`，由 `src/icon.rs` 载入。
