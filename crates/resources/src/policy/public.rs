//! What a public response may become. Fields this engine has no feature for
//! cannot ask anything of it, so only the ones named here have an effect.
use super::{Fields, MediaType, StaticError, StaticResponse, charset, media};
use crate::csp::Policies;
use crate::{Get, Origin, Response, ResponseDecoder, Subresource, Url};

#[derive(Clone, Debug, Default)]
pub(crate) struct Demands {
    policies: Policies,
    integrity: bool,
    legacy_csp: bool,
}

impl Demands {
    pub fn permits(&self, kind: Subresource, target: &Url, page: &Origin, moved: bool) -> bool {
        // No linked sheet or script can prove its integrity here yet.
        let proven = matches!(
            kind,
            Subresource::Style | Subresource::Script | Subresource::Code
        );
        !(self.integrity && proven) && self.policies.permits(kind, target, page, moved)
    }

    pub fn permits_search(&self) -> bool {
        !self.legacy_csp && self.policies.permits_search()
    }

    /// Whether scripts written in the page itself may run.
    pub fn permits_inline(&self) -> bool {
        !self.integrity && !self.legacy_csp && self.policies.permits_inline()
    }

    pub fn blocks_inline_script(&self) -> bool {
        self.integrity || self.legacy_csp || self.policies.blocks_inline_script()
    }

    pub fn style_blocks(&self) -> u8 {
        self.policies.style_blocks()
    }
}

impl ResponseDecoder {
    pub(crate) fn finish_public(
        self,
        request: &Get,
    ) -> Result<(StaticResponse, Demands), StaticError> {
        let response = self.finish().map_err(StaticError::Framing)?;
        let fields = Fields(&response.headers);
        if matches!(response.status, 301 | 302 | 303 | 307 | 308) {
            // INVARIANT: Nothing else in a redirect counts. The next hop is
            // planned, resolved and authenticated from the beginning.
            return Ok((
                StaticResponse::Redirect(fields.redirect(request)?),
                Demands::default(),
            ));
        }
        let mut demands = Demands::default();
        for (name, value) in &response.headers {
            match name.as_str() {
                // A download needs a destination the person chose. Never
                // draw one as a page instead.
                "content-disposition" if attachment(value) => return Err(StaticError::Policy),
                "content-security-policy" => demands.policies.add_header(value),
                "integrity-policy" => demands.integrity = true,
                // A legacy policy cannot relax modern CSP. Keep the
                // static response usable without interpreting its value.
                "x-content-security-policy" | "x-webkit-csp" => demands.legacy_csp = true,
                _ => {}
            }
        }
        let (media, body) = content(request, response)?;
        Ok((StaticResponse::Content { media, body }, demands))
    }
}

fn attachment(value: &str) -> bool {
    let kind = value.split(';').next().unwrap_or_default();
    kind.trim_ascii().eq_ignore_ascii_case("attachment")
}

fn content(request: &Get, response: Response) -> Result<(MediaType, Vec<u8>), StaticError> {
    let status = response.status;
    let fields = Fields(&response.headers);
    let declared = fields
        .all("content-type")
        .filter_map(media::Declared::parse);
    let declared = declared.last();
    let body = response.body;
    match request.kind() {
        None => {
            // Sites explain a missing page in the page itself. Show that
            // text, and report the bare status only when there is none.
            if !(200..600).contains(&status) || body.is_empty() || matches!(status, 204 | 205) {
                return Err(StaticError::Status(status));
            }
            let kind = declared
                .as_ref()
                .map_or_else(|| media::sniff_text(&body), |d| d.text())
                .ok_or(StaticError::MediaType)?;
            let label = declared.as_ref().and_then(|d| d.charset.as_deref());
            let text = charset::decode(&body, label, true);
            Ok((
                MediaType::Html,
                match kind {
                    media::Text::Markup => text.into_bytes(),
                    media::Text::Plain => media::plain_page(&text).into_bytes(),
                },
            ))
        }
        Some(_) if !(200..300).contains(&status) => Err(StaticError::Status(status)),
        Some(Subresource::Style) => {
            // INVARIANT: Another kind of file never becomes style rules, even
            // when its bytes happen to parse.
            let sheet = declared.filter(|d| d.essence == "text/css");
            let sheet = sheet.ok_or(StaticError::MediaType)?;
            let text = charset::decode(&body, sheet.charset.as_deref(), false);
            Ok((MediaType::Css, text.into_bytes()))
        }
        Some(Subresource::Script | Subresource::Code) => {
            let code = declared.filter(|d| media::script(&d.essence));
            let code = code.ok_or(StaticError::MediaType)?;
            let text = charset::decode(&body, code.charset.as_deref().or(Some("utf-8")), false);
            Ok((MediaType::Script, text.into_bytes()))
        }
        Some(Subresource::Data) => {
            let declared = declared.ok_or(StaticError::MediaType)?;
            let media = media::data(&declared.essence).ok_or(StaticError::MediaType)?;
            let label = declared.charset.as_deref().or(Some("utf-8"));
            Ok((media, charset::decode(&body, label, false).into_bytes()))
        }
        Some(Subresource::Image) => {
            let essence = declared.as_ref().map_or("", |d| &d.essence);
            let media = media::sniff_image(&body, essence).ok_or(StaticError::MediaType)?;
            Ok((media, body))
        }
    }
}
