# panel-sdk (Rust)

Terrazzo Panel 的 Rust 插件 SDK。绑定由 `wit-bindgen` 在编译期从
`wit/panel-plugin.wit` 生成，因此 `DisplayBlock` / `BadgeStatus` 就是契约类型本身，
SDK 里**没有**任何手写副本。

```rust
use panel_sdk::{DisplayBlock, Plugin};

struct MyPlugin;

impl Plugin for MyPlugin {
    fn fetch(&self) -> Vec<DisplayBlock> {
        vec![DisplayBlock::Text("Hello from plugin".into())]
    }
}

panel_sdk::export_plugin!(MyPlugin);
```

## 用模板起手

```bash
cp -r templates/minimal ../panel-examples/my-plugin
cd ../panel-examples/my-plugin
# 改 Cargo.toml 的 name / plugin.json 的 id、name
../../scripts/build-plugin.sh my-plugin
```

## 能力面（全部经由宿主）

```rust
use panel_sdk::host_functions::{config, config_or, credential, header, http_get};

let base = config_or("base_url", "http://localhost:8080");
let token = credential("token");                 // 宿主从 OS keychain 取
let body = http_get(&format!("{base}/message"), &[header("X-Gotify-Key", &token.unwrap_or_default())])?;
```

| 函数 | 说明 |
| --- | --- |
| `config(key)` / `config_or(key, default)` | 读 manifest `config` 解析后的非敏感值 |
| `credential(key)` | 读 manifest `credentials` 中声明的凭据（keychain） |
| `http_get(url, headers)` | 走宿主 allowlist 的 HTTP GET |

插件**没有** socket、文件系统或环境变量能力：唯一的外部通道就是上面三个 host function。

## 两个踩过的坑（写给未来的自己）

1. **WIT `variant` case 只能有一个 payload 类型**，`badge(badge-status, string)` 非法，
   多字段要用 `record`（契约里是 `badge-view`）。
2. `wit_bindgen::generate!` 的导出宏默认叫 `export`（`#[macro_export]` 的真实名是
   `__export_<world>_impl`）。跨 crate 使用时必须设置
   `default_bindings_module: "panel_sdk"`，否则宏展开成 `self::export!`，
   在插件 crate 里找不到。

## 同步 WIT

`wit/panel-plugin.wit` 是 `panel-spec` 的副本，漂移由宿主的 `scripts/sync-wit.sh --check` 拦截。
