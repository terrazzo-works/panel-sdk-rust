use panel_sdk::{Align, BadgeStatus, Plugin, Ui, UiBuilder};

#[derive(Default)]
struct MyPlugin;

impl Plugin for MyPlugin {
    fn render(&self) -> Ui {
        // Containers take child indices and return the new node's index, so a
        // plugin can nest row / column / grid as deep as it likes. The whole
        // tree still has exactly one root.
        let mut ui = UiBuilder::new();
        let title = ui.text("Hello from plugin");
        let badge = ui.badge(BadgeStatus::Ok, "live");
        let header = ui.row(&[title, badge], 8, Align::Center);
        let items = ui.list(vec!["first".into(), "second".into()]);
        let rule = ui.divider();
        let root = ui.column(&[header, rule, items], 6, Align::Stretch);
        ui.finish(root)
    }
}

panel_sdk::export_plugin!(MyPlugin);
