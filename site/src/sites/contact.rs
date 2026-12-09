use rust_pages::{
    a, br, div, h1, h2, p,
    page::Page,
    style::Style,
    theme::Theme,
    widget::{ToElement, container::Container},
};

use crate::{
    components::{
        browser_content::BrowserContent,
        link_button::LinkButton,
        site_data::{CITY, MAIL, NAME, PHONE, POSTAL_CODE, STREET, tel_href},
    },
    logo::{LogoFull, LogoStandalone},
};

pub struct Contact;

impl Page for Contact {
    type Data = ();

    fn path(_: &Self::Data) -> std::path::PathBuf {
        "contact".into()
    }

    fn load_data(&self) -> anyhow::Result<Self::Data> {
        Ok(())
    }

    fn settings(_: &Self::Data, settings: &mut rust_pages::page::PageSettings) {
        settings
            .title("Kontakt")
            .description("Kontaktieren Sie uns per E-Mail oder Telefon.");
    }

    fn view(_: &Self::Data) -> impl ToElement<'_, Self> {
        div![
            h1!("Kontakt"),
            div![
                div![LogoStandalone].class("contact-logo contact-logo-standalone"),
                div![LogoFull].class("contact-logo contact-logo-full"),
                div![
                    Container::new("address")
                        .child(div![NAME])
                        .child(div![STREET])
                        .child(div![format!("{} {}", POSTAL_CODE, CITY)]),
                    h2!("Kontaktinformationen"),
                    p![BrowserContent::new(
                        a(format!("E-Mail: {}", MAIL)).href(format!("mailto:{}", MAIL))
                    )],
                    p![BrowserContent::new(
                        a(format!("Tel: {}", PHONE)).href(tel_href())
                    )],
                    h2!("Geschäftszeiten"),
                    p![
                        "Mo-Do: 09:00 - 16:30",
                        br(),
                        "Fr: 09:00 - 12:00",
                        br(),
                        Container::new("b").child("24-Stunden-Notdienst")
                    ],
                    div![BrowserContent::new(
                        LinkButton::new()
                            .label("Zu Kontakten hinzufügen")
                            .href("/Rahn-IT.vcf")
                            .download("Rahn-IT.vcf")
                    )]
                    .class("contact-actions")
                ]
                .class("contact-copy")
            ]
            .class("contact-card")
        ]
    }

    fn style(_theme: &dyn Theme) -> Vec<Style<Self>> {
        let divider = "1px solid color-mix(in srgb, currentColor 20%, transparent)";
        vec![
            Style::new(".contact-card")
                .flex()
                .margin("3rem 0")
                .border_radius("1.75rem")
                .background_color("color-mix(in srgb, currentColor 6%, transparent)")
                .property("overflow", "hidden"),
            Style::new(".contact-logo")
                .width("22rem")
                .padding("3rem")
                .box_sizing("border-box"),
            Style::new(".contact-logo svg").width_full().height("auto"),
            Style::new(".contact-logo-full").display("none"),
            Style::new(".contact-copy")
                .margin("1.25rem 0")
                .padding(".75rem 2rem")
                .property("border-inline-start", divider),
            Style::new(".contact-copy address").property("font-style", "normal"),
            Style::new(".contact-copy h2")
                .padding("1.5rem 0 .25rem 0")
                .margin("0"),
            Style::new(".contact-copy a[href^=\"mailto:\"], .contact-copy a[href^=\"tel:\"]")
                .color_inherit()
                .text_decoration_underline(),
            Style::new(".contact-actions")
                .margin("2rem 0 0 0")
                .text_align_right(),
            Style::media_query(
                "(max-width: 47.999rem)",
                [
                    Style::new(".contact-card").flex_column(),
                    Style::new(".contact-logo").width_full().padding("2rem"),
                    Style::new(".contact-logo-standalone").display("none"),
                    Style::new(".contact-logo-full").display("block"),
                    Style::new(".contact-logo svg")
                        .max_width("16rem")
                        .margin("0 auto")
                        .display("block"),
                    Style::new(".contact-copy")
                        .margin("0 1.25rem")
                        .padding("1.25rem 0")
                        .property("border-inline-start", "none")
                        .property("border-block-start", divider),
                    Style::new(".contact-actions").text_align_center(),
                ],
            ),
        ]
    }
}
