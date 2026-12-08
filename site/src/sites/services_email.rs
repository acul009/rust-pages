use rust_pages::{a, div, h1, h2, h3, p, page::Page, style::Style, theme::Theme, widget::picture};

use crate::components::{phone::Phone, service_card::ServiceCard, site_data::asset_path};

pub struct ServicesEmail;

pub struct Data {
    pub email: picture::Handle,
    pub mailcow: picture::Handle,
    pub dmarc: picture::Handle,
}

impl Page for ServicesEmail {
    type Data = Data;

    fn path(_: &Self::Data) -> std::path::PathBuf {
        "services/email".into()
    }

    fn load_data(&self) -> anyhow::Result<Self::Data> {
        Ok(Data {
            email: picture::Handle::create(&asset_path("images/services/email.png"))?,
            mailcow: picture::Handle::create(&asset_path("images/services/mailcow.jpg"))?,
            dmarc: picture::Handle::create(&asset_path("images/services/dmarc.jpg"))?,
        })
    }

    fn settings(_: &Self::Data, settings: &mut rust_pages::page::PageSettings) {
        settings
            .title("E-Mail")
            .description("Hier finden Sie alle Informationen rund um unsere E-Mail-Dienste.");
    }

    fn view(data: &Self::Data) -> impl rust_pages::widget::ToElement<'_, Self> {
        div![
            h1!("Unsere E-Mail-Dienste"),
            p!("E-Mail ist und bleibt der entscheidende Nachrichtenkanal für geschäftliche Kommunikation. Mit unserer Hilfe kommen Ihre E-Mails zuverlässig an."),
            ServiceCard::<Self>::new("Rahn-IT Mail-Gateway", &data.email).body(div![
                p!("Unser E-Mail-Gateway ist die perfekte Ergänzung für Ihren Mailserver."),
                h3!("Spam-Filter und Virenscanner"),
                p!("Eingehende Mails werden von unserem leistungsstarken Spam-Filter unter die Lupe genommen."),
                p!("Dieser sortiert nicht nur große Mengen an ungewollter Werbung aus, sondern schützt auch vor Viren und Betrugsversuchen."),
                h3!("E-Mails wie aus dem Lehrbuch"),
                p!("Unser System sorgt dafür, dass Ihre E-Mails den neuesten Standards entsprechen."),
                p!("Jede E-Mail wird mittels des DKIM-Verfahrens digital signiert und entspricht den nötigen SPF- und DMARC-Vorgaben."),
                p!("So können Sie sichergehen, dass Ihre E-Mails nie wieder grundlos im Spam-Ordner landen."),
                h3!("Immer einen Schritt voraus"),
                p!("Dank fortlaufender Überwachung geht keine E-Mail mehr spurlos verloren."),
                p!("Wir behalten ein wachsames Auge auf Ihren Mailverkehr, passen den Spam-Filter laufend an und schalten uns bei auffallenden Problemen selbstständig ein.")
            ]),
            ServiceCard::<Self>::new("On-Premise Mailserver", &data.mailcow).body(div![
                p!("Sie benötigen einen eigenen Mailserver?"),
                p!("Wir installieren und verwalten Ihren ganz eigenen E-Mail-Server direkt bei Ihnen im Betrieb."),
                p!("So bleiben Sie unabhängig von großen Anbietern und können so viele E-Mails speichern, wie auf Ihre Festplatten passen."),
                p!("Wir nutzen das hervorragende Mailcow-System und kombinieren es bei Bedarf mit unserem Mail-Gateway zu einer leistungsstarken Gesamtlösung."),
                p!("Mailcow setzt auf in der Branche verbreitete und bewährte Software wie Postfix und Dovecot und bietet die perfekte Mischung aus Bedienbarkeit, Flexibilität und Zuverlässigkeit."),
                p!("In Kombination mit unserem E-Mail-Gateway erhalten Sie eine leistungsstarke E-Mail-Lösung.")
            ]),
            ServiceCard::<Self>::new("DMARC-Überwachung", &data.dmarc).body(div![
                p!("Haben Sie kein Interesse an unserem Gateway, aber Ihre E-Mails landen trotzdem im Spam-Ordner?"),
                p!("Mithilfe von DMARC-Berichten können Sie nicht nur feststellen, ob Ihre E-Mails auch ankommen, sondern kommen auch Betrügern, die unter Ihrem Namen handeln, schnell auf die Schliche."),
                p!("Wir übernehmen für Sie die Einrichtung und Auswertung eingehender DMARC-Berichte."),
                p!("Dadurch sind Sie stets informiert, sollte etwas an Ihrem Mail-System nicht stimmen.")
            ]),
            h2!("Geht das auch auf Deutsch?"),
            p!("Wer nicht gerade einen Mail-Server betreibt, mag sich wundern, was denn die ganzen Abkürzungen bedeuten sollen. Damit Sie nicht im Dunkeln tappen, haben wir die ausgeschriebenen Abkürzungen noch einmal sinngemäß übersetzt."),
            div![
                h3!("SMTP – Einfaches Post-Transport-Protokoll"),
                p!("Wie der Name bereits ahnen lässt, wird dieses Protokoll verwendet, um E-Mails zu versenden. Und das ist auch schon alles, was SMTP kann - dadurch bleibt es erstaunlich simpel."),
                p!("SMTP ist ein altes Protokoll. Die erste Version wurde 1982 veröffentlicht und ist damit etwa so alt wie das Internet."),
                p!("Damals blickte man voller Zuversicht und Enthusiasmus in die Zukunft. Niemand kam auf die Idee, sich anzumaßen, einen falschen Absender anzugeben."),
                p!("SMTP bietet von sich aus also keine Möglichkeit, zu prüfen, ob der Absender denn korrekt ist. Genauso können Sie einen beliebigen Absender auf einen Brief schreiben und diesen einwerfen."),
                h3!("SPF – Rahmenwerk zur Absender-Prüfung"),
                p!("Um gegen gefälschte Absender vorzugehen, wurde 2006 SPF spezifiziert."),
                p!("SPF ist eine simple, aber effektive Maßnahme, um gefälschte E-Mails zu vermeiden. Als Besitzer einer Internet-Domäne können Sie angeben, welche Server berechtigt sind, unter Ihrem Namen E-Mails zu versenden."),
                p!("Wenn Ihre E-Mails beim Empfänger ankommen, gleicht dieser den sendenden Server mit der von Ihnen veröffentlichten Liste ab."),
                p!("Sie kennen das Prinzip zum Beispiel schon von der Bank - dort geben Sie auch an, wer denn auf Ihr Konto zugreifen darf."),
                h3!("DKIM – Von der Domäne signierte E-Mails"),
                p!("SPF ist ein wichtiger Schritt, kann aber nicht immer verwendet werden und ist zuweilen leicht zu überlisten."),
                p!("Mit DKIM werden ausgehende E-Mails digital signiert. Eine solche Signatur kann praktisch nicht gefälscht werden. So kann verhindert werden, dass jemand unserem eigentlich vertrauenswürdigen Briefträger einen gefälschten Brief unterjubelt."),
                p!("Auch wenn SPF nicht genutzt werden kann, ist DKIM eine hilfreiche Maßnahme."),
                h3!("DMARC – Berichterstattung und Konformität"),
                p!("DMARC ist die letzte Stufe moderner E-Mail-Absicherung."),
                p!("Zum einen kann der Domänenbesitzer festlegen, was mit Nachrichten passiert, bei welchen die Verifizierung teilweise oder vollständig fehlgeschlagen ist."),
                p!("Zum anderen senden die Empfänger der E-Mails regelmäßige Berichte an den Besitzer der Absender-Domäne. Dadurch kann schnell festgestellt werden, wenn Konfigurationsfehler vorliegen. Zusätzlich werden auch Mails gemeldet, die gefälscht wurden. Dadurch kann in einigen Fällen gegen die Fälscher vorgegangen werden."),
                h2!("Noch Fragen?"),
                p!("Sind Sie sich unsicher, ob Sie einen unserer Dienste benötigen, oder haben Sie weitere Fragen bezüglich des Mail-Verkehrs? Rufen Sie uns an:"),
                Phone,
                p![a("Mehr über Mailcow").href("https://mailcow.email/")]
            ].class("plain-copy")
        ]
    }

    fn style(_theme: &dyn Theme) -> Vec<Style<Self>> {
        vec![
            Style::new(".plain-copy h3")
                .padding("1.5rem 0 .25rem 0")
                .margin("0"),
        ]
    }
}
