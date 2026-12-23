import io
import unittest
from unittest.mock import patch

from publishers import LIMIT, TARGETS, body, fetch
from state import Refused


class Reply(io.BytesIO):
    def __init__(self, data, status=200, **headers):
        super().__init__(data)
        self.status = status
        self.getheader = headers.get


class Publishers(unittest.TestCase):
    def test_refuse_redirects_and_encoding_before_read(self):
        for response in (Reply(b"x", 302), Reply(b"x", **{"Content-Encoding": "gzip"}),
                         Reply(b"x", **{"Content-Length": "1,1"}),
                         Reply(b"x", **{"Content-Length": "1", "Transfer-Encoding": "chunked"})):
            with self.assertRaises(Refused):
                body(response)
            self.assertEqual(response.tell(), 0)

    def test_exact_cap_and_short_read(self):
        data = b"x" * LIMIT
        self.assertEqual(body(Reply(data)), data)
        for reply in (Reply(data + b"x"), Reply(b""), Reply(b"x", **{"Content-Length": "2"})):
            with self.assertRaises(Refused):
                body(reply)

    def test_only_one_get_per_fixed_source(self):
        self.assertEqual(set(TARGETS), {"rootca3", "e2m03", "apple", "schema",
                                       "amazon_policy", "apple_policy"})
        with patch("publishers.ssl.SSLContext"), patch("publishers.http.client.HTTPSConnection") as client:
            with self.assertRaises(KeyError):
                fetch("https://other.invalid")
            client.assert_not_called()
            for key, (host, path) in TARGETS.items():
                client.reset_mock()
                client.return_value.getresponse.return_value = Reply(b"x")
                self.assertEqual(fetch(key), b"x")
                self.assertEqual(client.call_args.args, (host,))
                client.return_value.request.assert_called_once_with(
                    "GET", path, headers={"Connection": "close"})
                client.return_value.close.assert_called_once()
