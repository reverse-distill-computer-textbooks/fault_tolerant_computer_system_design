# Fault-Tolerant Computer System Design: start here

A detected anomaly is not yet a diagnosis. A diagnosis is not yet recovery. Start by naming the failure, the fault assumptions, and the evidence available to the system. Then decide which layer can safely hold, retry, isolate, reconfigure, or restore service.

![Observation, diagnosis, and recovery are distinct stages.](images/diagnosis-cycle.svg)

## Reading routes

- Begin with [dependability goals](chapters/01.md) and compare [architectural patterns](chapters/02.md).
- Examine [distributed mechanisms](chapters/03.md), then contrast the [historical case studies](chapters/04.md) without assuming two systems use identical recovery contracts.
- Compare [experiments](chapters/05.md), [analytical estimates](chapters/06.md), [software recovery](chapters/07.md), and [system diagnosis](chapters/08.md). A narrow experimental result does not, by itself, validate a field model.

## Diagnosis lab

[Python](examples/python/diagnosis.py), [Python tests](examples/python/test_diagnosis.py), and [Rust](examples/rust/diagnosis.rs) enumerate bounded faulty sets for an abstract graph. With two toy reports, either component 0 or 1 could be the sole faulty one. A third independent report from a component that must be healthy under the candidate it rules out leaves only component 1. [Run the lab and tests](examples/diagnosis.md).

Treat zero, one, and multiple candidates as distinct outcomes. Zero challenges the assumptions or observations; one resolves the toy snapshot under the model; several call for better evidence. A missing test is not a pass.

## Parity lab

[Run the SystemVerilog parity bench](examples/parity.md) to check exactly what an even-parity bit detects. Two flipped bits can change the delivered word without raising an error; that limitation is a test outcome, not a DUT bug.
