//! Files that only measure or advertise. Running them costs a page most of
//! its time here and shows a reader nothing, so nobody asks for them.
const HOSTS: &[&str] = &[
    "2mdn.net",
    "adobedtm.com",
    "ads-twitter.com",
    "adsafeprotected.com",
    "amazon-adsystem.com",
    "amplitude.com",
    "bat.bing.com",
    "braze.com",
    "chartbeat.com",
    "chartbeat.net",
    "clarity.ms",
    "concert.io",
    "cookielaw.org",
    "criteo.com",
    "criteo.net",
    "crwdcntrl.net",
    "datadoghq-browser-agent.com",
    "demdex.net",
    "doubleclick.net",
    "doubleverify.com",
    "facebook.net",
    "fullstory.com",
    "google-analytics.com",
    "googleadservices.com",
    "googlesyndication.com",
    "googletagmanager.com",
    "googletagservices.com",
    "hotjar.com",
    "krxd.net",
    "mixpanel.com",
    "moatads.com",
    "newrelic.com",
    "nr-data.net",
    "omtrdc.net",
    "ophan.theguardian.com",
    "onetrust.com",
    "optimizely.com",
    "outbrain.com",
    "parsely.com",
    "permutive.com",
    "privacy-mgmt.com",
    "quantcount.com",
    "quantserve.com",
    "rubiconproject.com",
    "scorecardresearch.com",
    "segment.com",
    "segment.io",
    "sentry-cdn.com",
    "sentry.io",
    "taboola.com",
];

pub fn skipped(host: &str) -> bool {
    HOSTS.iter().any(|known| {
        host.strip_suffix(known)
            .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
    })
}

#[cfg(test)]
#[test]
fn whole_names_match_and_lookalikes_do_not() {
    assert!(skipped("www.googletagmanager.com") && skipped("sentry.io"));
    assert!(!skipped("notsentry.io") && !skipped("sentry.io.a.test"));
}
