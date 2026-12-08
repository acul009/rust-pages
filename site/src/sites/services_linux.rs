use rust_pages::{div, h1, h2, h3, p, page::Page, style::Style, theme::Theme, widget::picture};

use crate::components::{phone::Phone, service_card::ServiceCard, site_data::asset_path};

pub struct ServicesLinux;

pub struct Data {
    pub proxmox: picture::Handle,
    pub linux: picture::Handle,
}

impl Page for ServicesLinux {
    type Data = Data;

    fn path(_: &Self::Data) -> std::path::PathBuf {
        "services/linux".into()
    }

    fn load_data(&self) -> anyhow::Result<Self::Data> {
        Ok(Data {
            proxmox: picture::Handle::create(&asset_path("images/services/proxmox.jpg"))?,
            linux: picture::Handle::create(&asset_path("images/services/linux.jpg"))?,
        })
    }

    fn settings(_: &Self::Data, settings: &mut rust_pages::page::PageSettings) {
        settings
            .title("Linux und Proxmox")
            .description("Wir bieten Beratung und Dienstleistungen rund um Linux.");
    }

    fn view(data: &Self::Data) -> impl rust_pages::widget::ToElement<'_, Self> {
        div![
            h1!("Linux und Proxmox"),
            ServiceCard::<Self>::new("Proxmox-VE", &data.proxmox).body(div![
                p!("Mit unserer Expertise übernehmen wir die Einrichtung, Wartung und Überwachung Ihrer Proxmox-Infrastruktur. Wir kümmern uns um regelmäßige Updates, Backup-Lösungen und die Integration in Ihre bestehende IT-Landschaft."),
                h3!("Hohe Zuverlässigkeit"),
                p!("Proxmox basiert auf der stabilen und bewährten Debian-Plattform, sowie der leistungsfähigen KVM-Virtualisierung und bietet eine robuste und zuverlässige Virtualisierungsumgebung für Ihre Server."),
                h3!("Überlegene Datenintegrität"),
                p!("Mit dem Dateisystem ZFS und dem Proxmox-Backup-Server im Gepäck, bietet das Proxmox-Virtual-Environment einen hervorragenden Schutz Ihrer Daten.")
            ]),
            ServiceCard::<Self>::new("Linux-Server", &data.linux).body(div![
                p!("Sie haben Interesse am Einsatz von Linux oder suchen jemanden, der Ihre vorhandene Infrastruktur betreut? Dann sind Sie bei uns genau richtig!"),
                h3!("Flexibilität"),
                p!("Ob eine PostgreSQL-Datenbank, ein Webserver oder gleich eine ganze Nextcloud - Linux-Server sind enorm flexibel. Nicht umsonst fußt das Internet auf den Schultern von Linux."),
                h3!("Effizienz"),
                p!("Linux-Systeme können im höchsten Maße ressourcenschonend sein. Dadurch eignen sich Linux-Maschinen auch hervorragend um bestehende Windows-Netzwerke mit zusätzlichen Funktionen wie z.B. einem VPN-Zugang zu ergänzen.")
            ]),
            h2!("Warum Linux?"),
            div![
                h3!("Linux ist zuverlässig"),
                p!("Aufgrund der hohen Zuverlässigkeit setzen Unternehmen aus der ganzen Welt auf Linux. Darunter Google, Amazon und selbst Microsoft nutzen Linux für deren Cloud-Infrastruktur."),
                h3!("Linux ist sicher"),
                p!("Linux-Systeme bieten überragende Sicherheit. Zusätzlich zu strengen Zugriffsrechten bietet Linux diverse Sandbox-Systeme. Dank des simplen Aufbaus, bleibt weniger Angriffsfläche für Malware."),
                h3!("Linux ist unabhängig"),
                p!("Linux gehört niemandem, da es Open-Source ist. Das bedeutet, jeder kann den Programmcode kopieren, ändern und kostenlos verwenden, wie er möchte. Die GPL-Lizenz verlangt lediglich, dass Änderungen und Verbesserungen wieder geteilt werden."),
                p!("Sie können Ihre Infrastruktur unabhängig von einem einzelnen Anbieter betreiben. Linux wird von einem weltweiten Zusammenschluss von Programmierern entwickelt und wird von keiner einzelnen Firma kontrolliert. So bleibt Ihre Infrastruktur souverän."),
                h2!("Noch Fragen?"),
                p!("Sind Sie sich unsicher, ob wir der richtige Ansprechpartner für Ihr Problem sind?"),
                p!("Für Ihre Fragen haben wir immer ein offenes Ohr - und wenn wir doch einmal nicht helfen können, dann kennen wir vielleicht jemanden, der es kann."),
                Phone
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
