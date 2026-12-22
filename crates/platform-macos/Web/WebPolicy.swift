import Foundation

enum WebPolicy {
    enum Failure: LocalizedError {
        case invalid, missingProvider

        var errorDescription: String? {
            switch self {
            case .invalid: return "Enter a valid web address without embedded credentials."
            case .missingProvider: return "Choose an HTTPS search provider before searching."
            }
        }
    }

    static func address(_ input: String, provider: URL?) throws -> URL {
        let text = input.trimmingCharacters(in: .whitespacesAndNewlines)
        // INVARIANT: suspicious URLs never fall through into a provider query.
        guard !text.isEmpty, !text.contains("\\"),
              !text.hasPrefix("/"), text.rangeOfCharacter(from: .controlCharacters) == nil
        else { throw Failure.invalid }

        let first = text.prefix { !"/?#".contains($0) }
        let host = first.lowercased()
        let explicit = host == "http:" || host == "https:"
        let bareHost = host == "localhost" || host.hasPrefix("localhost:")
            || host.hasPrefix("[") || (host.contains(".") && !host.contains(" "))
        if explicit || bareHost {
            let candidate = explicit ? text : "https://" + text
            guard !candidate.contains(" "),
                  candidate.range(of: "%(?![0-9a-fA-F]{2})", options: .regularExpression) == nil,
                  let url = URL(string: candidate), permits(url)
            else { throw Failure.invalid }
            return url
        }
        guard !text.contains("@"), !host.contains(":"), !text.contains("://") else { throw Failure.invalid }
        guard let provider, permits(provider), provider.scheme?.lowercased() == "https",
              var components = URLComponents(url: provider, resolvingAgainstBaseURL: false)
        else { throw Failure.missingProvider }
        var items = (components.queryItems ?? []).filter { $0.name != "q" }
        items.append(URLQueryItem(name: "q", value: text))
        components.queryItems = items
        // Form decoders commonly treat a literal plus as a space.
        components.percentEncodedQuery = components.percentEncodedQuery?
            .replacingOccurrences(of: "+", with: "%2B")
        guard let url = components.url else { throw Failure.invalid }
        return url
    }

    static func permits(_ url: URL) -> Bool {
        let authority = url.absoluteString.drop(while: { $0 != ":" }).dropFirst(3)
            .prefix { !"/?#".contains($0) }
        guard !authority.hasSuffix(":"), let scheme = url.scheme?.lowercased(), ["https", "http"].contains(scheme),
              url.user == nil, url.password == nil, (1...65535).contains(url.port ?? 443),
              let host = url.host, !host.isEmpty, !host.contains("%")
        else { return false }
        if host.contains(":") {
            let literal = host.hasPrefix("[") && host.hasSuffix("]") ? String(host.dropFirst().dropLast()) : host
            var address = in6_addr()
            return inet_pton(AF_INET6, literal, &address) == 1
        }
        let dns = host.hasSuffix(".") ? host.dropLast() : host[...]
        return !dns.isEmpty && dns.utf8.count <= 253
            && dns.split(separator: ".", omittingEmptySubsequences: false).allSatisfy { label in
                (1...63).contains(label.count) && label.first != "-" && label.last != "-"
                    && label.allSatisfy { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "-") }
            }
    }
}
