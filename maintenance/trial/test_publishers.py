import http.client
import io
import os
import tempfile
import unittest
from unittest.mock import patch

from publishers import LIMIT, ROOTS, TARGETS, batch, body, fetch, system_roots, url
from state import Refused


class Reply(io.BytesIO):
    def __init__(self, data, status=200, **headers):
        super().__init__(data)
        self.status = status
        self.getheader = headers.get


class Publishers(unittest.TestCase):
    def test_refuse_redirects_and_encoding_before_read(self):
        for response in (*(Reply(b"x", status) for status in (301, 302, 303, 304, 307, 308, 206)),
                         Reply(b"x", **{"Content-Encoding": "gzip"}),
                         Reply(b"x", **{"Content-Length": "1,1"}),
                         Reply(b"x", **{"Content-Length": "1", "Transfer-Encoding": "chunked"})):
            with self.assertRaises(Refused):
                body(response)
            self.assertEqual(response.tell(), 0)

    def test_exact_cap_and_short_read(self):
        data = b"x" * LIMIT
        chunked = {"Transfer-Encoding": "chunked"}
        self.assertEqual(body(Reply(data, **{"Content-Length": str(LIMIT)})), data)
        self.assertEqual(body(Reply(data, **chunked)), data)
        for reply in (Reply(data + b"x", **chunked), Reply(b"", **chunked),
                      Reply(b"x", **{"Content-Length": "2"}), Reply(b"x"),
                      Reply(b"x", **{"Transfer-Encoding": "gzip, chunked"})):
            with self.assertRaises(Refused):
                body(reply)

    def test_only_one_get_per_fixed_source(self):
        self.assertEqual(set(TARGETS), {"rootca3", "e2m01", "e2m03", "e2m04", "apple", "schema",
                                       "apple_policy"})
        # One batch asks for the page's own issuer and no sister of it.
        self.assertEqual(batch("e2m01"), ("rootca3", "e2m01", "apple", "schema", "apple_policy"))
        for other in ("e2m02", "rootca3", "apple", "", None, "e2m01.crl"):
            with self.assertRaisesRegex(Refused, "unapproved issuer"):
                batch(other)
        self.assertEqual(url("apple"), "https://valid.apple.com/ct/log_list/current_log_list.json")
        self.assertEqual(url("apple_policy"), "https://raw.githubusercontent.com/apple/"
                         "apple-root-program/main/ct/ct-policy.md")
        with (patch("publishers.system_roots") as roots, patch("publishers.verified_context") as trust,
              patch("publishers.http.client.HTTPSConnection") as client):
            with self.assertRaises(KeyError):
                fetch("https://other.invalid")
            client.assert_not_called()
            for key, (host, path) in TARGETS.items():
                client.reset_mock()
                client.return_value.getresponse.return_value = Reply(
                    b"x", **{"Content-Length": "1"})
                self.assertEqual(fetch(key), b"x")
                self.assertEqual(client.call_args.args, (host, 443))
                self.assertIs(client.call_args.kwargs["context"], trust.return_value)
                roots.assert_called_with(ROOTS)
                client.return_value.request.assert_called_once_with(
                    "GET", path, headers={"Connection": "close"})
                client.return_value.close.assert_called_once()

    def test_a_cut_chunked_body_is_not_complete(self):
        class Wire:
            def __init__(self, data):
                self.data = data

            def makefile(self, _):
                return io.BytesIO(self.data)

        head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"
        for tail, complete in ((b"1\r\nx\r\n0\r\n\r\n", True), (b"1\r\nx\r\n", False),
                               (b"2\r\nx", False)):
            reply = http.client.HTTPResponse(Wire(head + tail), method="GET")
            reply.begin()
            with self.subTest(tail=tail):
                if complete:
                    self.assertEqual(body(reply), b"x")
                else:
                    with self.assertRaises(http.client.IncompleteRead):
                        body(reply)

    def test_proxy_settings_cannot_choose_the_peer(self):
        with (patch.dict(os.environ, {"HTTPS_PROXY": "http://127.0.0.1:9", "ALL_PROXY": "x"}),
              patch("publishers.system_roots"), patch("publishers.verified_context"),
              patch("http.client.socket.create_connection", side_effect=OSError) as dial):
            with self.assertRaises(OSError):
                fetch("apple")
        self.assertEqual([call.args[0] for call in dial.call_args_list], [("valid.apple.com", 443)])

    def test_root_bundle_must_be_a_system_file(self):
        with tempfile.TemporaryDirectory() as temp:
            path = os.path.join(temp, "roots.pem")
            with open(path, "wb") as file:
                file.write(b"roots")
            real = os.stat(path)
            for owner, mode, good in ((0, 0o100644, True), (501, 0o100644, False),
                                      (0, 0o100664, False), (0, 0o100646, False), (0, 0o020644, False)):
                meta = os.stat_result((mode, *real[1:4], owner, *real[5:]))
                with self.subTest(owner=owner, mode=oct(mode)), patch("publishers.os.fstat", return_value=meta):
                    if good:
                        self.assertEqual(system_roots(path), b"roots")
                    else:
                        with self.assertRaises(Refused):
                            system_roots(path)
            os.symlink(path, path + ".link")
            with self.assertRaises(OSError):
                system_roots(path + ".link")
