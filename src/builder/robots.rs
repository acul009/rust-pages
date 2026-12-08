use anyhow::{Result, ensure};
use std::fmt::Write;

/// A group of crawl rules for one user agent, or `*` for all agents.
#[derive(Debug, Clone)]
pub struct RobotsGroup {
    agent: String,
    rules: Vec<(&'static str, String)>,
}

impl RobotsGroup {
    pub fn new(agent: impl Into<String>) -> Self {
        Self {
            agent: agent.into(),
            rules: Vec::new(),
        }
    }

    pub fn allow(mut self, path: impl Into<String>) -> Self {
        self.rules.push(("Allow", path.into()));
        self
    }

    pub fn disallow(mut self, path: impl Into<String>) -> Self {
        self.rules.push(("Disallow", path.into()));
        self
    }
}

/// Builds robots.txt. By default every crawler may visit every path, and the
/// generated sitemap is advertised whenever the site has a base URL.
#[derive(Debug, Clone)]
pub struct RobotsTxt {
    groups: Vec<RobotsGroup>,
    include_sitemap: bool,
}

impl Default for RobotsTxt {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            include_sitemap: true,
        }
    }
}

impl RobotsTxt {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adding groups replaces the implicit allow-all group.
    pub fn group(mut self, group: RobotsGroup) -> Self {
        self.groups.push(group);
        self
    }

    pub fn include_sitemap(mut self, include: bool) -> Self {
        self.include_sitemap = include;
        self
    }

    pub(super) fn render(&self, base_url: Option<&str>) -> Result<String> {
        let mut output = String::new();
        if self.groups.is_empty() {
            output.push_str("User-agent: *\nDisallow:\n");
        }
        for group in &self.groups {
            ensure!(
                !group.agent.trim().is_empty() && !group.agent.contains(['\n', '\r', '#']),
                "invalid robots.txt user agent"
            );
            if !output.is_empty() {
                output.push('\n');
            }
            writeln!(output, "User-agent: {}", group.agent)?;
            if group.rules.is_empty() {
                output.push_str("Disallow:\n");
            }
            for (directive, path) in &group.rules {
                ensure!(
                    (path.is_empty() || path.starts_with('/')) && !path.contains(['\n', '\r', '#']),
                    "invalid robots.txt path: {path:?}"
                );
                writeln!(output, "{directive}: {path}")?;
            }
        }
        if let Some(base) = base_url.filter(|_| self.include_sitemap) {
            ensure!(!base.contains(['\r', '\n']), "invalid sitemap base URL");
            writeln!(
                output,
                "\nSitemap: {}/sitemap.xml",
                base.trim_end_matches('/')
            )?;
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_crawl_policy_and_sitemap() {
        let robots = RobotsTxt::default();
        assert_eq!(robots.render(None).unwrap(), "User-agent: *\nDisallow:\n");
        assert_eq!(
            robots.render(Some("https://example.org/")).unwrap(),
            "User-agent: *\nDisallow:\n\nSitemap: https://example.org/sitemap.xml\n"
        );
    }

    #[test]
    fn custom_groups_with_sitemap_disabled() {
        let robots = RobotsTxt::new()
            .group(
                RobotsGroup::new("*")
                    .disallow("/draft/")
                    .allow("/draft/public/"),
            )
            .group(RobotsGroup::new("ExampleBot").disallow("/"))
            .include_sitemap(false);
        assert_eq!(
            robots.render(Some("https://example.org")).unwrap(),
            "User-agent: *\nDisallow: /draft/\nAllow: /draft/public/\n\nUser-agent: ExampleBot\nDisallow: /\n"
        );
    }
}
