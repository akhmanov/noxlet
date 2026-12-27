import unittest
from itertools import combinations

from slotcheck import first_free


class SlotcheckTests(unittest.TestCase):
    def test_exact_gap_and_no_space(self):
        self.assertEqual(first_free(540, 630, 30, [(540, 570), (600, 630)]), 570)
        self.assertIsNone(first_free(540, 630, 31, [(540, 570), (600, 630)]))

    def test_unsorted_overlapping_and_outside(self):
        busy = [(580, 600), (510, 570), (565, 585), (710, 730)]
        original = busy.copy()
        self.assertEqual(first_free(540, 660, 45, busy), 600)
        self.assertEqual(busy, original)

    def test_invalid_input_including_late_error(self):
        for args in [(0, 0, 1, []), (-1, 60, 1, []), (0, 1441, 1, []),
                     (0, 60, 0, []), (0, 60, 1, [(50, 50)]),
                     (0, 60, 1, [(50, 49)]), (0, 60, 1, [(80, 1441)])]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                first_free(*args)

    def test_against_minute_by_minute_search(self):
        intervals = list(combinations(range(9), 2))
        for a in intervals:
            for b in intervals:
                for duration in range(1, 7):
                    expected = next((t for t in range(1, 8 - duration)
                                     if all(t + duration <= x or t >= y
                                            for x, y in (a, b))), None)
                    self.assertEqual(first_free(1, 7, duration, [a, b]), expected,
                                     (a, b, duration))

    def test_exact_minutes_and_day_boundaries(self):
        self.assertEqual(first_free(540, 600, 30, ([540, 547],)), 547)
        self.assertEqual(first_free(0, 1440, 1440, []), 0)
        self.assertEqual(first_free(1439, 1440, 1, []), 1439)
        self.assertIsNone(first_free(0, 1440, 1441, []))

    def test_malformed_inputs(self):
        for args in [(False, 60, 2, []), (0, 60.0, 2, []), (0, 60, True, []),
                     (0, 60, 2, None), (0, 60, 2, [(5,)]), (0, 60, 2, [(1, True)]),
                     (0, 60, 2, [(1, 2, 3)]), (0, 60, 2, ['12'])]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                first_free(*args)


if __name__ == '__main__':
    unittest.main()
