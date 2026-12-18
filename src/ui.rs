//! Compile local UI assets into the executable. No public asset routes are needed.
use base64::{engine::general_purpose::STANDARD, Engine};
use std::sync::OnceLock;

fn svg_uri(svg: &[u8]) -> String {
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg))
}

// Keep each page's scripts in one shared scope, in initialization order.
// Load the store last so its handlers can use the page's existing controls.
fn render(template: &str, styles: &str, script: &str) -> String {
    template
        .replace(
            "{{brand}}",
            &svg_uri(include_bytes!("../icons/krkor-logo.svg")),
        )
        .replace("{{mark}}", &svg_uri(include_bytes!("../icons/krkor.svg")))
        .replace("{{styles}}", styles)
        .replace("{{script}}", script)
        .replace(
            "</body>",
            concat!("<script>", include_str!("store-ui.js"), "</script></body>"),
        )
}

pub(crate) fn tv() -> &'static str {
    static PAGE: OnceLock<String> = OnceLock::new();
    PAGE.get_or_init(|| {
        render(
            include_str!("../tv.html"),
            include_str!("../ui/tv/style.css"),
            concat!(
                include_str!("../ui/tv/home.js"),
                include_str!("../ui/tv/shutdown.js"),
                include_str!("../ui/tv/player.js"),
                include_str!("../ui/tv/controls.js"),
            ),
        )
    })
}

pub(crate) fn remote() -> &'static str {
    static PAGE: OnceLock<String> = OnceLock::new();
    PAGE.get_or_init(|| {
        render(
            include_str!("../remote.html"),
            include_str!("../ui/remote/style.css"),
            concat!(
                include_str!("../ui/remote/session.js"),
                include_str!("../ui/remote/dialogs.js"),
                include_str!("../ui/remote/shutdown.js"),
                include_str!("../ui/remote/controls.js"),
                include_str!("../ui/remote/touchpad.js"),
                include_str!("../ui/remote/bootstrap.js"),
            ),
        )
        .replace("{{quality}}", include_str!("../ui/remote/quality.js"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_render_their_assets_once() {
        for page in [tv(), remote()] {
            for placeholder in ["{{styles}}", "{{script}}", "{{quality}}"] {
                assert!(!page.contains(placeholder));
            }
            assert_eq!(page.matches(include_str!("store-ui.js")).count(), 1);
        }
        assert!(remote().contains(include_str!("../ui/remote/quality.js")));
    }
}
