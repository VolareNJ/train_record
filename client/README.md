> AI 生成

# 训练记录 WASM 客户端

手机优先的 iced 0.14 客户端，编译为 WebAssembly，与 `server` 同源部署。

## 构建

前置：

```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk
# wasm-opt 必须用 binaryen >= 123
# Ubuntu 24.04 apt 的 binaryen 108 会错误改写 externref table 的导出索引，
# 浏览器启动时报 RangeError: WebAssembly.Table.grow(): failed to grow table by 4，
# 页面只剩背景色。可下载官方 release 后把 wasm-opt 放进 /usr/local/bin。
```

构建：

```bash
cd client
trunk build --release
```

输出目录由 `Trunk.toml` 指定为 `../server/static/app`。构建完成后：

```text
http://<服务器>:<PORT>/static/app/
```

`Trunk.toml` 的 `public_url` 固定为 `/static/app/`，故资源引用均在同源路径下，
无需修改服务端路由。

## 本地开发

```bash
# 终端一：后端
cd server
PORT=8080 cargo run

# 终端二：前端热重载（/api 代理到 8080）
cd client
trunk serve
```

打开 `http://127.0.0.1:8081/static/app/`。代理使浏览器视 `/api` 为同源，
Cookie 与 Bearer 认证均可用。

## 认证

1. 登录 `POST /api/v1/login`，响应体含 `token`，同时写入 HttpOnly Cookie。
2. WebAssembly 端 Cookie 由浏览器自动携带；内存中的 token 以
   `Authorization: Bearer <token>` 发送（服务端 API 守卫已支持）。
3. 刷新页面后浏览器 Cookie 维持登录态；原生开发版把 token 存到
   `~/.config/train_record_client/token`。

## 布局与输入

- 视口宽度未及 `840px`，正文依次纵排，页底设今日、训练、历史、动作、我的五项。宽度达 `840px`，导航移至页首，今日概览、训练记录、月历与趋势页分栏显示。
- 视口不足 `360px` 时，左右各留 `12px`。高度不足 `460px` 时，底栏仅留文字。表单正文可滚动，保存键与校验提示常驻页底。
- `index.html` 依 `visualViewport` 调整画布高度，以 `safe-area-inset-*` 避开屏幕边缘。手指滑动时滚动正文，轻触时操作控件。
- 触屏输入经隐藏输入框转交 iced。输入类型见 `src/keyboard.rs`，组数与次数用整数键盘，重量用小数键盘。校验时须兼顾中文输入法、退格、回车、横竖屏切换及软键盘收放。
- 主色为 `#c3f45b`，底色为 `#0e1011`。字体与图标见 [资源说明](assets/README.md)。

## 离线与体积

- `trunk build --release` 默认启用 `wasm-opt`。当前 WASM 未压缩时约十三兆字节。
- `server/sw.js` 对 `/static/app/` 与 `/static/app/index.html` 优先取网络响应，离线时读取缓存。带哈希之 JS 与 WASM 静态资源优先读缓存。
- 更换同名静态资源时，须同步更新 `server/sw.js` 中之 `CACHE` 版本。部署时将新 `sw.js` 与后端程序置于同一目录。
