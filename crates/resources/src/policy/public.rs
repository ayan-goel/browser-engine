//! Wire 3. Discard reviewed inert fields inside the child, before any
//! metadata can become a request, a log entry or part of a receipt.
use super::{Fields, StaticError, StaticResponse};
use crate::csp::Policies;
use crate::{Get, Origin, ResponseDecoder, Subresource, Url};

#[derive(Clone, Debug, Default)]
pub(crate) struct Demands {
    policies: Policies,
    integrity: bool,
    legacy_csp: bool,
}

impl Demands {
    pub fn permits(&self, kind: Subresource, target: &Url, page: &Origin, moved: bool) -> bool {
        // No linked sheet can prove its integrity in this engine yet.
        !(self.integrity && kind == Subresource::Style)
            && self.policies.permits(kind, target, page, moved)
    }

    pub fn permits_search(&self) -> bool {
        !self.legacy_csp && self.policies.permits_search()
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
        let redirect = match response.status {
            200 => false,
            301 | 302 | 303 | 307 | 308 => true,
            code => return Err(StaticError::Status(code)),
        };
        let fields = Fields(&response.headers);
        let mut demands = Demands::default();
        let mut declared = None;
        let mut seen = std::collections::HashSet::new();
        for (name, value) in &response.headers {
            let first = seen.insert(name);
            match name.as_str() {
                "content-type" if first => {
                    declared = Some(super::media_type(value).ok_or(StaticError::MediaType)?);
                }
                "content-type" => return Err(StaticError::MediaType),
                "location" if redirect => (),
                "location" => return Err(StaticError::Location),
                "connection" if first && value.eq_ignore_ascii_case("close") => (),
                "content-length" | "transfer-encoding" | "content-encoding" if first => (),
                "x-content-type-options" if first && value.eq_ignore_ascii_case("nosniff") => (),
                "x-content-type-options" => return Err(StaticError::Policy),
                "content-disposition" if first && value.eq_ignore_ascii_case("inline") => (),
                "content-security-policy" => demands.policies.add_header(value),
                "integrity-policy" => demands.integrity = true,
                // A legacy policy cannot relax modern CSP. Keep the
                // static response usable without interpreting its value.
                "x-content-security-policy" | "x-webkit-csp" => demands.legacy_csp = true,
                _ if inert(name) => (),
                _ => return Err(StaticError::Policy),
            }
        }
        if redirect {
            return Ok((
                StaticResponse::Redirect(fields.redirect(request)?),
                Demands::default(),
            ));
        }
        // INVARIANT: The same-origin-only broker cannot represent an opaque
        // origin. Fail the document before accepting its base or any child.
        if request.kind().is_none() && demands.policies.opaque() {
            return Err(StaticError::Policy);
        }
        let media = declared.ok_or(StaticError::MediaType)?;
        super::check_content(media, request, &response.body)?;
        let content = StaticResponse::Content {
            media,
            body: response.body,
        };
        Ok((content, demands))
    }
}

// ADR 097 records the feature exclusions behind each group. A new
// capability requires revisiting this list before it can observe fields.
fn inert(name: &str) -> bool {
    matches!(
        name,
        "strict-transport-security"
            | "set-cookie"
            | "referrer-policy"
            | "permissions-policy"
            | "content-security-policy-report-only"
            | "integrity-policy-report-only"
            | "cross-origin-resource-policy"
            | "cross-origin-opener-policy"
            | "cross-origin-embedder-policy"
            | "cross-origin-opener-policy-report-only"
            | "cross-origin-embedder-policy-report-only"
            | "alt-svc"
            | "nel"
            | "report-to"
            | "reporting-endpoints"
            | "server-timing"
            | "vary"
            | "age"
            | "via"
            | "link"
            | "date"
            | "last-modified"
            | "expires"
            | "server"
            | "etag"
            | "cache-control"
            // The reader neither operates a shared cache nor forwards
            // diagnostics. Only these exact field names are inert.
            | "cache-status"
            | "cdn-cache-control"
            | "cloudflare-cdn-cache-control"
            | "cf-cache-status"
            | "cf-ray"
            | "accept-ranges"
            | "content-language"
            | "access-control-allow-origin"
            | "access-control-allow-credentials"
    ) || name.starts_with("x-")
}
