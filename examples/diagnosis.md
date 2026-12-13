# Diagnose an abstract three-component system

The lab implements a small Preparata–Metze–Chien (PMC) observation model. Each report is a directed pair `observer → subject` plus pass or fail. A healthy observer reports the subject's state correctly; a faulty observer may report either result. The state is static during a snapshot, and at most the selected budget of components is faulty. The lab does not control actual devices, identify software vulnerabilities, or account for temporal, correlated-test, or shared-sensor faults.

The solver lists every bounded faulty set consistent with the observation. One result is identifiable for this snapshot under these assumptions; several are ambiguous. No candidates means the reports and the assumed graph, budget, or fault model cannot all be correct. An unobserved edge is not a pass.

For the demo, `0→1: fail` and `1→2: pass` admit either 0 or 1 as the sole faulty component. Adding `2→0: pass` rules out 0, assuming at most one fault. The lists are printed as three-bit masks with component 0 in the rightmost position.

Run from the repository root:

~~~sh
python3 examples/python/diagnosis.py
python3 -m unittest discover -s examples/python -p test_diagnosis.py -v
rustc --edition=2021 examples/rust/diagnosis.rs -o /tmp/diagnosis
/tmp/diagnosis
rustc --edition=2021 --test examples/rust/diagnosis.rs -o /tmp/diagnosis-test
/tmp/diagnosis-test
~~~

The independent test oracle generates observations for each actual fault set; it does not call the inference checker to label the observations. Six possible directed arcs on three components have three states each: missing, pass, or fail. The tests compare the complete candidate sets for all 729 signatures and four budgets: 2,916 cases per implementation. Enumerating up to 12 components makes the model transparent, not scalable.
