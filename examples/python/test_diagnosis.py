from itertools import combinations, product
import unittest

from diagnosis import candidates


class DiagnosisTests(unittest.TestCase):
    def test_exhaustive_three_node_syndromes(self):
        nodes = set(range(3))
        arcs = sorted((a, b) for a in nodes for b in nodes if a != b)
        # Generate observations under each hypothesized true faulty set,
        # including missing reports, which imposes no constraint.
        oracle = {}
        for size in range(4):
            for failed in combinations(sorted(nodes), size):
                faulty = set(failed)
                mask = sum(2**v for v in faulty)
                permitted = [
                    (0, 1, 2) if a in faulty else (0, 2 if b in faulty else 1)
                    for a, b in arcs
                ]
                for signature in product(*permitted):
                    oracle.setdefault(signature, set()).add((size, mask))
        for signature in product(range(3), repeat=6):
            reports = [(a, b, state == 2) for (a, b), state in zip(arcs, signature) if state]
            for budget in range(4):
                expected = sorted(m for k, m in oracle.get(signature, ()) if k <= budget)
                self.assertEqual(candidates(3, budget, reports), expected)

    def test_boundary_and_validation(self):
        self.assertEqual(candidates(1, 1, ()), [0, 1])
        self.assertEqual(candidates(3, 0, [(0, 1, True)]), [])
        self.assertEqual(candidates(12, 0, ()), [0])
        for args in (
            (0, 0, ()), (13, 1, ()), (2, 3, ()), (2, -1, ()),
            (2, 1, [(0, 0, False)]), (2, 1, [(0, 2, False)]),
            (2, 1, [(0, 1, False), (0, 1, True)]), (2, 1, [(0, 1, 1)]),
        ):
            with self.assertRaises(ValueError):
                candidates(*args)
