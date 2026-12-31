import unittest

from identity import compare


class IdentityTests(unittest.TestCase):
    def test_reject_copies(self):
        for other in ([1, 2, 3], [-2, -4, -6], [.25, .5, .75]):
            with self.subTest(other=other), self.assertRaisesRegex(ValueError, "Proportional"):
                list(compare(["A", "B"], [[1, 2, 3], other], 60))

    def test_distinct_but_close(self):
        self.assertEqual(len(list(compare(["A", "B"], [[1, 2], [1, 2.001]], 60))), 2)

    def test_invalid(self):
        for other in ([0, 0], [1, float("nan")], [1, float("inf")]):
            with self.assertRaises(ValueError):
                list(compare(["A", "B"], [[1, 2], other], 60))
        with self.assertRaises(ValueError):
            list(compare(["A", "A"], [[1, 2], [2, 1]], 60))


if __name__ == "__main__":
    unittest.main()
