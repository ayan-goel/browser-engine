//! What counts as the page's own site when one of its scripts asks for more.
use crate::{Origin, Url, dns};

/// INVARIANT: The host that sent the page, with or without `www`, or a name
/// below it, over HTTPS on the same port. A list of public suffixes is not
/// needed, since nothing above the page's own name is ever included.
pub fn same_site(page: &Origin, url: &Url) -> bool {
    let bare = |host: &str| {
        let host = host.to_ascii_lowercase();
        host.strip_prefix("www.").map(str::to_owned).unwrap_or(host)
    };
    let (site, target) = (bare(page.host()), url.origin());
    let host = target.host().to_ascii_lowercase();
    page.scheme() == "https"
        && target.scheme() == "https"
        && target.port() == page.port()
        && !dns::is_literal(&host)
        && (bare(&host) == site || host.strip_suffix(&site).is_some_and(|h| h.ends_with('.')))
}

#[cfg(test)]
#[test]
fn only_the_page_s_own_name_and_names_below_it_are_its_site() {
    let page = Url::parse("https://www.a.test/x").unwrap();
    for (address, same) in [
        ("https://www.a.test/y?z", true),
        ("https://a.test/", true),
        ("https://api.a.test/", true),
        ("https://b.test/", false),
        ("https://nota.test/", false),
        ("https://a.test.b.test/", false),
        ("https://test/", false),
        ("https://www.a.test:8443/", false),
        ("http://www.a.test/", false),
    ] {
        let url = Url::parse(address);
        assert_eq!(
            url.is_ok_and(|url| same_site(page.origin(), &url)),
            same,
            "{address}"
        );
    }
    let deep = Url::parse("https://me.host.test/").unwrap();
    let other = Url::parse("https://you.host.test/").unwrap();
    assert!(!same_site(deep.origin(), &other));
}
