//! Offline address decisions for trusted shell input. A decision grants no
//! permission to dispatch a request or record a visit.
#![forbid(unsafe_code)]

use crate::profile::Mode;
use crate::site::{self, Page};
use resources::{Get, RequestError, Url};

#[cfg(test)]
mod tests;

pub enum Event<'a> {
    Editing,
    Submit,
    /// The caller supplies explicit consent for this submission only.
    SubmitWithProvider {
        mode: Mode,
        provider: &'a str,
    },
}

pub enum Decision {
    Editing,
    Fixture(Fixture),
    Https(Url),
    // Never retain the submitted words or combine them with a provider URL.
    Search { provider: Url },
}

pub struct Fixture(Page);

impl Fixture {
    pub fn url(&self) -> &Url {
        &self.0.url
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    InvalidInput,
    Address(RequestError),
    UnknownFixture,
    SearchDisabled,
    InvalidProvider,
}

/// Use the committed fixture URL as the base, even during a provisional load.
pub fn classify(base: &Url, text: &str, event: Event<'_>) -> Result<Decision, Refusal> {
    if matches!(event, Event::Editing) {
        return Ok(Decision::Editing);
    }
    let text = site::checked_reference(text).ok_or(Refusal::InvalidInput)?;

    // INVARIANT: Search has its own positive grammar. A failed address or
    // blocked port must never disclose a destination to a search provider.
    if text.contains(' ')
        && text.chars().all(|c| c == ' ' || c.is_alphanumeric())
        && text.chars().any(char::is_alphabetic)
    {
        return search(event);
    }

    // Joining a bare host as a path first could erase it via /../ and give
    // an external or forbidden address the identity of a bundled document.
    let path = text.split(['?', '#']).next().unwrap();
    let relative = path.is_empty()
        || path.starts_with('/')
        || path.starts_with("./")
        || path.starts_with("../")
        || site::document_name(path);
    let url = if relative {
        base.join(text)
    } else {
        Url::parse_address(text)
    }
    .map_err(|e| Refusal::Address(RequestError::Url(e)))?;

    if relative || url.origin().scheme() == "fixture" {
        let page = Page::from_url(url).map_err(|_| Refusal::UnknownFixture)?;
        return Ok(Decision::Fixture(Fixture(page)));
    }
    Get::document(url.clone()).map_err(Refusal::Address)?;
    Ok(Decision::Https(url))
}

fn search(event: Event<'_>) -> Result<Decision, Refusal> {
    // Private windows cannot inherit a normal provider. There is no stored
    // setting or private override in the offline harness.
    let Event::SubmitWithProvider {
        mode: Mode::Normal,
        provider,
    } = event
    else {
        return Err(Refusal::SearchDisabled);
    };
    let provider = Url::parse(provider).map_err(|_| Refusal::InvalidProvider)?;
    if provider.fragment().is_some() || provider.request_target().contains('?') {
        return Err(Refusal::InvalidProvider);
    }
    Get::document(provider.clone()).map_err(|_| Refusal::InvalidProvider)?;
    Ok(Decision::Search { provider })
}

pub(crate) fn reader_page(current: &Page, text: &str) -> Result<Page, &'static str> {
    // The native reader supplies no provider and can only consume the
    // compiled bytes carried by a successful fixture decision.
    match classify(&current.url, text, Event::Submit) {
        Ok(Decision::Fixture(fixture)) => Ok(fixture.0),
        Err(Refusal::InvalidInput | Refusal::Address(_)) => Err(site::INVALID),
        _ => Err(site::UNAVAILABLE),
    }
}
