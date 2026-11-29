use panel_sdk::{DisplayBlock, Plugin};

struct MyPlugin;

impl Plugin for MyPlugin {
    fn fetch(&self) -> Vec<DisplayBlock> {
        vec![DisplayBlock::Text("Hello from plugin".into())]
    }
}

panel_sdk::export_plugin!(MyPlugin);
