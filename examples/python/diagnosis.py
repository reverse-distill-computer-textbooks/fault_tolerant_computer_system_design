"""Exact diagnoses for a tiny, closed directed tester model."""


def candidates(n, budget, reports):
    """Return ascending faulty-set masks consistent with all reports."""
    if not 1 <= n <= 12 or not 0 <= budget <= n:
        raise ValueError("expected 1 <= n <= 12 and 0 <= budget <= n")
    reports = tuple(reports)
    seen = set()
    for observer, subject, failed in reports:
        if (
            not 0 <= observer < n
            or not 0 <= subject < n
            or observer == subject
            or type(failed) is not bool
            or (observer, subject) in seen
        ):
            raise ValueError("invalid or duplicate directed report")
        seen.add((observer, subject))
    return [
        mask for mask in range(1 << n)
        if mask.bit_count() <= budget
        and all(
            mask & (1 << observer) or bool(mask & (1 << subject)) == failed
            for observer, subject, failed in reports
        )
    ]


def demo():
    reports = ((0, 1, True), (1, 2, False), (2, 0, False))
    for count in (2, 3):
        masks = candidates(3, 1, reports[:count])
        print(f"reports={count}: " + ",".join(f"{mask:03b}" for mask in masks))


if __name__ == "__main__":
    demo()
