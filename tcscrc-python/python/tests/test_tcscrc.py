"""The Python bridge gives what the crate does: the catalogue, found in
any spelling, every check value, CRCs of one's own, and values as bytes.
"""

import threading
import unittest

import tcscrc


class TestCatalogue(unittest.TestCase):
    def test_every_check_value(self) -> None:
        algorithms = tcscrc.catalogue()
        self.assertEqual(len(algorithms), 113)
        for a in algorithms:
            crc = tcscrc.Crc(a.params)
            self.assertEqual(crc.checksum(b"123456789"), a.check, a.name)

    def test_found_in_any_spelling(self) -> None:
        for name in ("CRC-16/CCITT", "crc-16/ccitt", "crc16_kermit", "KERMIT"):
            found = tcscrc.find(name)
            assert found is not None, name
            self.assertEqual(found.name, "CRC-16/KERMIT")
        self.assertIsNone(tcscrc.find("CRC-99/NOTHING"))
        darc = tcscrc.find("CRC-82/DARC")
        assert darc is not None
        self.assertEqual(darc.check, 0x09EA83F625023801FD612)
        self.assertEqual(darc.class_, "attested")


class TestCrc(unittest.TestCase):
    def test_by_name_and_in_pieces(self) -> None:
        crc = tcscrc.Crc("crc-32c")
        whole = crc.checksum(b"123456789")
        self.assertEqual(whole, 0xE3069283)
        digest = crc.digest()
        digest.update(b"1234")
        digest.update(memoryview(b"56789"))
        self.assertEqual(digest.finish(), whole)

    def test_own_parameters(self) -> None:
        params = tcscrc.Params(16, 0x1021, 0xFFFF)
        self.assertEqual(params.bytes, 2)
        self.assertEqual(tcscrc.Crc(params).checksum(b"123456789"), 0x29B1)

    def test_bad_parameters_are_refused(self) -> None:
        with self.assertRaises(tcscrc.ParamsError):
            tcscrc.Params(16, 0x1020)
        with self.assertRaises(ValueError):
            tcscrc.Params(0, 1)
        with self.assertRaises(ValueError):
            tcscrc.Crc("CRC-99/NOTHING")

    def test_shared_between_threads(self) -> None:
        crc = tcscrc.Crc("CRC-32")
        got: list[int] = []

        def run() -> None:
            got.append(crc.checksum(b"123456789"))

        threads = [threading.Thread(target=run) for _ in range(8)]
        for t in threads:
            t.start()
        for t in threads:
            t.join()
        self.assertEqual(got, [0xCBF43926] * 8)


class TestBytes(unittest.TestCase):
    def test_either_order(self) -> None:
        self.assertEqual(tcscrc.put(0x123456, "big", 3), b"\x12\x34\x56")
        self.assertEqual(tcscrc.put(0x123456, "little", 3), b"\x56\x34\x12")
        self.assertEqual(tcscrc.get("little", b"\x56\x34\x12"), 0x123456)
        with self.assertRaises(ValueError):
            tcscrc.put(1, "middle", 2)


class TestSimple(unittest.TestCase):
    def test_checks(self) -> None:
        for one in tcscrc.simple():
            self.assertEqual(one.checksum(b"123456789"), one.check)
            pieces = one.checksum(b"56789", one.checksum(b"1234"))
            self.assertEqual(pieces, one.check, one.name)
        self.assertEqual(
            [s.name for s in tcscrc.simple()],
            ["SUM-8", "SUM-16", "SUM-32", "XOR-8"],
        )

    def test_by_name(self) -> None:
        sum8 = tcscrc.Simple("sum_8")
        self.assertEqual(
            (sum8.name, sum8.combine, sum8.width), ("SUM-8", "sum", 8)
        )
        self.assertEqual(sum8.checksum(b"\xff\x02"), 1)
        self.assertEqual(tcscrc.Simple("XOR-8").combine, "xor")
        with self.assertRaises(ValueError):
            tcscrc.Simple("SUM-12")


if __name__ == "__main__":
    unittest.main()
