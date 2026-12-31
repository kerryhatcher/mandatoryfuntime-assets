import unittest
import inventory as inv


class RegionTests(unittest.TestCase):
    def test_source_comparison_uses_rust_f32_precision(self):
        shape = [[-9909.7998046875, -1538.0999755859375]]
        self.assertTrue(inv.same_points([(-9909.8, -1538.1)], shape))
        self.assertFalse(inv.same_points([(-9909.7, -1538.1)], shape))

    def test_signed_edges(self):
        self.assertEqual(inv.owner((-1001, -3, -999, 3)), (-1, 0))
        self.assertEqual(inv.owner((-1002, -4, -999, 3)), (-2, -1))

    def test_ids_survive_insertion_and_keep_duplicates_distinct(self):
        rows = ["area lot 0 0 1 0 1 1", "area grass 0 0 1 0 1 1"]
        ids = lambda xs: [inv.feature_id(s, xs[:i].count(s)) for i, s in enumerate(xs)]
        self.assertEqual(ids(rows)[1], ids(rows[1:])[0])
        self.assertEqual(len(set(ids(rows * 2))), 4)
