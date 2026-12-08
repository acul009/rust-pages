use rust_pages::{div, layout::Layout, main, style::Style, widget::ToElement};

use crate::components::{footer::Footer, navbar::NavBar};

pub struct MainLayout;

impl Layout for MainLayout {
    type Data = ();

    fn path(_data: &Self::Data) -> std::path::PathBuf {
        "".into()
    }

    fn load_data(&self) -> anyhow::Result<Self::Data> {
        Ok(())
    }

    fn view<'a>(
        _data: &'a Self::Data,
        page: impl ToElement<'a, Self>,
    ) -> impl rust_pages::widget::ToElement<'a, Self> {
        div![NavBar, main![div![page].class("main-inner")], Footer].class("page")
    }

    fn style() -> Vec<Style<Self>> {
        vec![
            Style::new(".page")
                .flex()
                .flex_column()
                .justify_content("center")
                .min_height("100vh")
                .font_size("1.1rem"),
            Style::new("main")
                .width_full()
                .border_box()
                .padding("6rem 2rem 0 2rem")
                .flex_grow("1"),
            Style::new(".main-inner")
                .width_full()
                .max_width("80rem")
                .margin("0 auto"),
        ]
    }
}

pub fn color_scheme() -> Vec<Style<()>> {
    vec![
        Style::new(":root").property("color-scheme", "dark"),
        Style::media_query(
            "(prefers-color-scheme: light)",
            [
                Style::new(":root")
                    .property("color-scheme", "light")
                    .property("--bc", "white")
                    .property("--tc", "#20252b")
                    .property("--pc", "#f0f2f4"),
                Style::new("a.link").color("#006466"),
                Style::new("a.link:hover").color("#00474a"),
            ],
        ),
    ]
}
