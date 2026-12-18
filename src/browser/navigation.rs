//! Validate direct webview navigation and normalize user-entered destinations.
use url::Url;

pub(super) fn safe(url: &Url) -> bool {
    if url.as_str() == "about:blank" {
        return true;
    }
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return false;
    }
    match url.host() {
        Some(url::Host::Ipv4(ip)) => {
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_multicast())
        }
        Some(url::Host::Ipv6(ip)) => {
            !(ip.is_loopback()
                || ip.is_unspecified()
                || ip.is_unique_local()
                || ip.is_unicast_link_local()
                || ip.to_ipv4().is_some())
        }
        Some(url::Host::Domain(d)) => {
            d.contains('.')
                && !d.ends_with(".local")
                && !d.ends_with(".localhost")
                && !d.ends_with(".internal")
        }
        _ => false,
    }
}
pub(super) fn destination(raw: &str) -> Result<Url, String> {
    let raw = raw.trim();
    if raw.is_empty() || raw.len() > 2000 {
        return Err("Enter an address or a search.".into());
    }
    let url = if raw.contains("://") {
        Url::parse(raw)
    } else if raw.contains('.') && !raw.contains(char::is_whitespace) {
        Url::parse(&format!("https://{raw}"))
    } else {
        Url::parse_with_params("https://search.brave.com/search", &[("q", raw)])
    };
    url.ok()
        .filter(|u| safe(u) && u.scheme() != "about")
        .ok_or("Use a public web address.".into())
}

#[cfg(test)]
mod tests {
    use super::{destination, safe};
    use url::Url;

    #[test]
    fn address_bar_rejects_local_or_credentialed_urls() {
        for address in [
            "https://127.0.0.1/",
            "https://[::1]/",
            "http://192.168.1.3/",
            "http://krkor.local/",
            "https://name:password@example.org/",
            "file:///x",
            "",
        ] {
            assert!(destination(address).is_err(), "{address}");
        }
    }

    #[test]
    fn resolves_public_hosts_and_encodes_search_terms() {
        assert_eq!(
            destination(" example.org/list ").unwrap().as_str(),
            "https://example.org/list"
        );
        let search = destination("test search & +").unwrap();
        assert_eq!(search.host_str(), Some("search.brave.com"));
        assert_eq!(search.query_pairs().next().unwrap().1, "test search & +");
    }

    #[test]
    fn allows_blank_webview_bootstrap() {
        assert!(safe(&Url::parse("about:blank").unwrap()));
    }
}
