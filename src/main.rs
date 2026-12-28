#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
use base64::{Engine, engine::general_purpose::STANDARD};
use dioxus::{
    desktop::{
        Config, LogicalSize, WindowBuilder,
        tao::window::{Icon, Theme},
    },
    prelude::*,
};
mod ui;
fn head() -> String {
    let font = STANDARD.encode(include_bytes!("../assets/inter.woff2"));
    format!(
        "<style>@font-face{{font-family:Inter;src:url(data:font/woff2;base64,{font}) format('woff2');font-weight:100 900}} {} {}</style><script>{}\n{}\n{}\n</script>",
        include_str!("../assets/xterm.css"),
        include_str!("../assets/app.css"),
        include_str!("../assets/xterm.js"),
        include_str!("../assets/addon-fit.js"),
        include_str!("../assets/addon-search.js")
    )
}
fn main() {
    let icon = Icon::from_rgba(include_bytes!("../assets/window.rgba").to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("Vesper VPS")
        .with_theme(Some(Theme::Dark))
        .with_content_protection(true)
        .with_window_icon(icon)
        .with_inner_size(LogicalSize::new(1280., 820.))
        .with_min_inner_size(LogicalSize::new(900., 620.));
    let config = Config::new()
        .with_window(window)
        .with_disable_context_menu(true)
        .with_background_color((12, 17, 20, 255))
        .with_custom_head(head())
        .with_navigation_handler(|url| {
            matches!(
                url,
                "dioxus://index.html/"
                    | "http://dioxus.index.html/"
                    | "https://dioxus.index.html/"
                    | "about:blank"
            )
        });
    #[cfg(not(target_os = "macos"))]
    let config = config.with_menu(None);
    LaunchBuilder::desktop().with_cfg(config).launch(ui::App);
}
