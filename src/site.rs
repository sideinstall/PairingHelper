//! Which site the QR code opens: the copy of Sideinstall Web the helper came
//! from, so it works wherever that's published, not just one domain.
//!
//! In order: `--site`; `$SIW_SITE`, which a site's helper.sh sets to itself;
//! on Windows, the page the exe was downloaded from (the browser writes it in
//! the file's Zone.Identifier as ReferrerUrl); then the project's own site.

/// Where Sideinstall Web is published by the project.
pub const PROJECT_SITE: &str = "https://sideinstall.github.io/";

pub fn default_site() -> String {
    if let Ok(s) = std::env::var("SIW_SITE")
        && let Some(site) = site_of(s.trim(), true)
    {
        return site;
    }
    #[cfg(windows)]
    if let Some(site) = downloaded_from() {
        return site;
    }
    PROJECT_SITE.into()
}

/// The site a page URL is on: scheme, host and the path's directory, without
/// query, fragment or file name. http only when `allow_http` (a dev server).
pub fn site_of(url: &str, allow_http: bool) -> Option<String> {
    let (scheme, rest) = match url.strip_prefix("https://") {
        Some(r) => ("https", r),
        None => ("http", url.strip_prefix("http://").filter(|_| allow_http)?),
    };
    let rest = &rest[..rest.find(['?', '#']).unwrap_or(rest.len())];
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    if host.is_empty() || host.contains('@') || host.chars().any(char::is_whitespace) {
        return None;
    }
    let dir = &path[..=path.rfind('/').unwrap_or(0)];
    Some(format!("{scheme}://{host}{dir}"))
}

#[cfg_attr(not(windows), allow(dead_code))]
/// The page a file was downloaded from, from its Zone.Identifier text:
/// ReferrerUrl, unless that's GitHub itself (a release page, not a site).
pub fn from_zone_identifier(text: &str) -> Option<String> {
    let referrer = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("ReferrerUrl="))?;
    let site = site_of(referrer.trim(), false)?;
    let host = site["https://".len()..]
        .split(['/', ':'])
        .next()?
        .to_ascii_lowercase();
    let github = host == "github.com"
        || host.ends_with(".github.com")
        || host.ends_with("githubusercontent.com");
    (!github).then_some(site)
}

#[cfg(windows)]
fn downloaded_from() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    // NTFS keeps it as an alternate data stream of the file.
    let text = std::fs::read_to_string(format!("{}:Zone.Identifier", exe.display())).ok()?;
    from_zone_identifier(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_site_of_a_page() {
        assert_eq!(
            site_of("https://sideinstall.com", false).as_deref(),
            Some("https://sideinstall.com/")
        );
        assert_eq!(
            site_of("https://sideinstall.com/#/devices?pair", false).as_deref(),
            Some("https://sideinstall.com/")
        );
        assert_eq!(
            site_of("https://example.org/app/index.html?x=1", false).as_deref(),
            Some("https://example.org/app/")
        );
        assert_eq!(
            site_of("https://example.org:8443/app/", false).as_deref(),
            Some("https://example.org:8443/app/")
        );
        assert_eq!(site_of("http://localhost:5173/", false), None);
        assert_eq!(
            site_of("http://localhost:5173/", true).as_deref(),
            Some("http://localhost:5173/")
        );
        assert_eq!(site_of("javascript:alert(1)", true), None);
        assert_eq!(site_of("https://user@evil/", false), None);
    }

    #[test]
    fn reads_where_a_download_came_from() {
        let zone = "[ZoneTransfer]\r\nZoneId=3\r\nReferrerUrl=https://sideinstall.com/\r\n\
                    HostUrl=https://github.com/sideinstall/PairingHelper/releases/download/v0.1.1/pair-helper-windows-x86_64.exe\r\n";
        assert_eq!(
            from_zone_identifier(zone).as_deref(),
            Some("https://sideinstall.com/")
        );
        // From the release page itself: not a site.
        let github = "[ZoneTransfer]\nZoneId=3\nReferrerUrl=https://github.com/sideinstall/PairingHelper/releases\n";
        assert_eq!(from_zone_identifier(github), None);
        assert_eq!(from_zone_identifier("[ZoneTransfer]\nZoneId=3\n"), None);
    }
}
