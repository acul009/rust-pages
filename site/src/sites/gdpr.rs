use rust_pages::{
    a, br, div, h1, h2, p, page::Page, style::Style, theme::Theme, widget::ToElement,
};

use crate::components::{
    mail::Mail,
    phone::Phone,
    site_data::{CITY, NAME, POSTAL_CODE, STREET},
};

pub struct Gdpr;

impl Page for Gdpr {
    type Data = ();

    fn path(_: &Self::Data) -> std::path::PathBuf {
        "gdpr".into()
    }

    fn load_data(&self) -> anyhow::Result<Self::Data> {
        Ok(())
    }

    fn settings(_: &Self::Data, settings: &mut rust_pages::page::PageSettings) {
        settings
            .title("Datenschutzerklärung")
            .description("Wie wir beim Besuch unserer Website und bei Kontaktanfragen mit Ihren personenbezogenen Daten umgehen.");
    }

    fn view(_: &Self::Data) -> impl ToElement<'_, Self> {
        div![
            h1!("Datenschutzerklärung"),
            h2!("Wer ist verantwortlich?"),
            p!["Heinz Rahn", br(), NAME, br(), STREET, br(), format!("{POSTAL_CODE} {CITY}")],
            p![Mail, br(), Phone],
            h2!("Besuch unserer Website"),
            p!("Wenn Sie eine Seite aufrufen, verarbeitet unser Webserver Ihre IP-Adresse und die Anfrage Ihres Browsers, um Ihnen die angeforderten Inhalte zu senden. Dafür nutzen wir einen virtuellen Server der Hetzner Online GmbH, Industriestr. 25, 91710 Gunzenhausen. Hetzner stellt uns die Serverinfrastruktur als Hosting-Dienstleister zur Verfügung."),
            p!("Unser berechtigtes Interesse ist es, Ihnen die Website zuverlässig bereitzustellen (Art. 6 Abs. 1 Buchst. f DSGVO). Unser Webserver benötigt Ihre IP-Adresse für die Dauer der Verbindung. Wir speichern auf unserem Webserver keine Zugriffsprotokolle. Die Website setzt keine Cookies ein und erfasst keine Nutzungsstatistiken."),
            h2!("Links und Downloads"),
            p!("Die Fernwartungssoftware laden Sie bei TeamViewer herunter, die Rahn-IT Toolbox bei GitHub. Wenn Sie einem solchen Link folgen, stellt Ihr Browser eine Verbindung zum jeweiligen Anbieter her. Dabei erhält dieser Ihre IP-Adresse. Das gilt auch, wenn Sie andere verlinkte Websites aufrufen."),
            h2!("Kontakt per E-Mail"),
            p!("Wenn Sie uns eine E-Mail schreiben, verwenden wir Ihre E-Mail-Adresse und den Inhalt Ihrer Nachricht, um Ihr Anliegen zu bearbeiten und Ihnen zu antworten."),
            p!("Geht es um einen Vertrag mit Ihnen oder um ein von Ihnen angefordertes Angebot, ist Art. 6 Abs. 1 Buchst. b DSGVO die Rechtsgrundlage. Sonstige Anfragen bearbeiten wir auf Grundlage unseres berechtigten Interesses, Fragen zu unserem Unternehmen und unseren Leistungen zu beantworten (Art. 6 Abs. 1 Buchst. f DSGVO)."),
            p!("Wir bewahren die Angaben so lange auf, wie wir sie für Ihr Anliegen oder einen daraus entstehenden Auftrag benötigen. Gelten gesetzliche Aufbewahrungspflichten, etwa für Geschäftsbriefe, bewahren wir die betreffenden Unterlagen bis zum Ablauf der gesetzlichen Frist auf (Art. 6 Abs. 1 Buchst. c DSGVO)."),
            h2!("Ihre Rechte"),
            p!("Sie können bei uns Auskunft über Ihre personenbezogenen Daten verlangen. Unter den gesetzlichen Voraussetzungen können Sie die Berichtigung, Löschung oder Einschränkung der Verarbeitung verlangen. Das Recht auf Datenübertragbarkeit gilt für Daten, die Sie uns bereitgestellt haben und die wir automatisiert auf Grundlage eines Vertrags oder einer Einwilligung verarbeiten. Für diese Anliegen erreichen Sie uns unter den oben genannten Kontaktdaten."),
            h2!("Widerspruch gegen die Verarbeitung"),
            p!("Soweit wir Daten aufgrund eines berechtigten Interesses verarbeiten, können Sie aus Gründen, die sich aus Ihrer besonderen Situation ergeben, jederzeit widersprechen (Art. 21 Abs. 1 DSGVO). Wir beenden dann die Verarbeitung, es sei denn, wir weisen zwingende schutzwürdige Gründe nach, die Ihre Interessen, Rechte und Freiheiten überwiegen, oder wir benötigen die Daten für die Geltendmachung, Ausübung oder Verteidigung von Rechtsansprüchen."),
            h2!("Beschwerde bei einer Aufsichtsbehörde"),
            p![
                "Wenn Sie der Ansicht sind, dass wir Ihre personenbezogenen Daten rechtswidrig verarbeiten, können Sie sich bei einer Datenschutzaufsichtsbehörde beschweren, zum Beispiel an Ihrem Wohnort oder bei der für uns zuständigen Behörde. In Bayern erreichen Sie das ",
                a("Bayerische Landesamt für Datenschutzaufsicht").href("https://www.lda.bayern.de/de/beschwerde.html").class("link"),
                "."
            ]
        ].class("privacy-notice")
    }

    fn style(_: &dyn Theme) -> Vec<Style<Self>> {
        vec![Style::new(".privacy-notice").max_width("75ch")]
    }
}
