"""Run with python3 tools/test_tuning.py, no render required."""
import unittest

import numpy as np

from check_tuning import KEYS, RATE, SAME_HZ, TIMES, cases, describe, levels, spread
from check_coupled import band


class TuningTests(unittest.TestCase):
    def test_threshold_and_next_peak(self):
        # One late 2 dB recovery, another below -40 dB and one below 1 dB.
        level = np.interp(TIMES, [.09, 1., 1.3, 2., 2.2, 3., 3.2, 7.91],
                          [0, -32, -30, -39, -38.2, -43, -41, -80])
        result = describe(level)
        self.assertTrue(result["meets"])
        self.assertEqual(result["counts"], [1, 1, 2])
        self.assertEqual(result["events"][0]["dip"], 1.)
        self.assertFalse(describe(-10 * TIMES)["meets"])

    def test_early_and_deep_returns_are_distinct_from_one_late_return(self):
        for db, rise in [(-20., 2.), (-30., 4.), (-40.1, 2.)]:
            level = np.interp(TIMES, [.09, 1., 1.3, 7.91], [0, db - rise, db, -80])
            self.assertFalse(describe(level)["meets"])

    def test_fast_band_matches_reference(self):
        t = np.arange(8 * RATE) / RATE
        x = np.cos(2 * np.pi * 440 * t) * np.exp(-t)
        times, ref = band(x, 69, 1)
        np.testing.assert_array_equal(TIMES, times)
        np.testing.assert_allclose(levels(x, 69, 1), ref - ref[times <= .30].max(), atol=1e-8)

    def test_grid_and_frequency_cap(self):
        self.assertEqual(len(set(cases())), len(list(cases())))
        self.assertEqual(spread(84, 200), spread(84, 300))
        self.assertLess(spread(84, 200)[0], 2)
        for key in KEYS:
            self.assertAlmostEqual(spread(key, SAME_HZ[key])[1], .453, delta=.002)


if __name__ == "__main__":
    unittest.main()
