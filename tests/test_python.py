import unittest
import numpy as np
from inkcommons_cursive import trace_skeleton

class TraceTest(unittest.TestCase):
    def test_deterministic_order_and_validation(self):
        data = np.zeros((20, 40), dtype=np.uint8)
        data[4:16, 5:9] = 255
        data[4:16, 25:29] = 255
        first = trace_skeleton(data)
        second = trace_skeleton(data)
        np.testing.assert_array_equal(first, second)
        values = np.sort(first[first >= 0])
        np.testing.assert_array_equal(values, np.arange(values.size))
        with self.assertRaises(ValueError):
            trace_skeleton(np.zeros((3, 3), dtype=np.uint8))
