import Foundation

/// Posts to the counter. The request says nothing about the phone: the
/// `User-Agent` and `Accept-Language` are set because iOS's own name its system
/// version and the player's languages.
struct HTTPCounterConnection: CounterConnection {
    private let request: URLRequest
    private let session: URLSession

    /// The address for a host name from the build settings, or `nil` if it is missing or isn't one.
    static func url(host: String?) -> URL? {
        guard let host, host.range(of: "^[A-Za-z0-9.-]+$", options: .regularExpression) != nil else { return nil }
        return URL(string: "https://\(host)/v1/counts")
    }

    /// - Parameter protocolClasses: for tests, what answers instead of the network.
    init(url: URL, appVersion: String, protocolClasses: [AnyClass]? = nil) {
        var request = URLRequest(url: url)
        request.httpMethod = "POST"
        request.httpShouldHandleCookies = false
        request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        request.setValue("Sudoku/\(appVersion)", forHTTPHeaderField: "User-Agent")
        request.setValue("*", forHTTPHeaderField: "Accept-Language")
        self.request = request

        let configuration = URLSessionConfiguration.ephemeral
        configuration.httpCookieStorage = nil
        configuration.urlCache = nil
        if let protocolClasses { configuration.protocolClasses = protocolClasses }
        session = URLSession(configuration: configuration)
    }

    func post(_ body: String) async throws -> Int {
        var request = request
        request.httpBody = Data(body.utf8)
        let (_, response) = try await session.data(for: request, delegate: StayHere())
        guard let http = response as? HTTPURLResponse else { throw URLError(.badServerResponse) }
        return http.statusCode
    }
}

/// Doesn't follow a redirect to another address; its status is the answer.
final class StayHere: NSObject, URLSessionTaskDelegate {
    func urlSession(
        _ session: URLSession, task: URLSessionTask, willPerformHTTPRedirection response: HTTPURLResponse,
        newRequest request: URLRequest, completionHandler: @escaping @Sendable (URLRequest?) -> Void
    ) {
        completionHandler(nil)
    }
}
