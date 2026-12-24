"""Portable controls for the receipt checks."""
import unittest

import check


def raster():
    return [" ".join(["raster", name, status or "-67062", receipt,
                      *(str(bool(flag)).lower() for flag in (named, sent, shown, 1))])
            for name, status, receipt, named, sent, shown in check.RASTER]


def broker():
    lines = []
    for name, status, page, part, close, ending, after in check.BROKER:
        cpu = check.CPU + (name == "cpu")
        peak = check.PEAK + (name == "memory")
        lines.append(f"broker {name} {status or '-67062'} {page} {part} {close} "
                     f"{ending or 'signal 24'} {cpu} {peak} {after} false")
    return lines


def change(lines, name, field, value):
    rows = [line.split() for line in lines]
    row, = [row for row in rows if row[1] == name]
    row[field] = value
    return [" ".join(row) for row in rows]


class Receipts(unittest.TestCase):
    def test_exact_receipts_pass(self):
        check.raster(raster())
        check.broker(broker())
        check.swap("raster", "raster swap -67050 5 false false")
        check.swap("broker", "broker swap -67061 untrusted signal 9 10 20")
        check.storm(["storm broker 24 6 8 100 200", "storm raster 20 4 2 true 0"])

    def test_each_weaker_renderer_receipt_fails(self):
        for name, field, value in (("wrong-hash", 2, "0"), ("wrong-hash", 5, "true"),
                                   ("gone", 2, "0"), ("stale", 6, "true"),
                                   ("resist", 3, "3"), ("resist", 7, "false"),
                                   ("complete", 6, "false"), ("exec", 3, "1")):
            with self.assertRaises(ValueError):
                check.raster(change(raster(), name, field, value))
        with self.assertRaises(ValueError):
            check.raster(raster()[:-1])

    def test_each_weaker_broker_receipt_fails(self):
        for name, field, value in (("wrong-team", 2, "0"), ("wrong-team", 3, "ok"),
                                   ("wrong-team", 10, "ok"), ("resist", 7, "15"),
                                   ("complete", 8, "0"), ("complete", 8, str(check.CPU + 1)),
                                   ("memory", 9, "1"), ("stale", 11, "true"),
                                   ("gone", 6, "none")):
            with self.assertRaises(ValueError):
                check.broker(change(broker(), name, field, value))

    def test_swaps_and_load_must_refuse_and_settle(self):
        for role, line in (("raster", "raster swap 0 5 false false"),
                           ("raster", "raster swap -67050 5 true false"),
                           ("broker", "broker swap -67050 ok signal 9 1 1")):
            with self.assertRaises(ValueError):
                check.swap(role, line)
        for lines in (["storm broker 24 6 7 1 1", "storm raster 20 4 2 true 0"],
                      ["storm broker 24 6 8 1 1", "storm raster 20 4 2 false 0"],
                      ["storm broker 24 6 8 1 1", "storm raster 20 4 2 true 1"]):
            with self.assertRaises(ValueError):
                check.storm(lines)


if __name__ == "__main__":
    unittest.main()
