# Even parity in a toy link

The encoder appends one parity bit. The checker recomputes even parity across the entire received word and flags an odd number of bit flips. It does not correct errors, detect every changed payload, or verify permitted values.

~~~sh
iverilog -g2012 -s parity_tb -o /tmp/parity-lab examples/systemverilog/parity_link.sv examples/systemverilog/parity_tb.sv
vvp /tmp/parity-lab
~~~

[RTL](systemverilog/parity_link.sv) and [bench](systemverilog/parity_tb.sv) compare the XOR reduction against a count-of-ones oracle for all 16 payloads and all 32 five-bit masks. All 160 two-bit cases alter the delivered payload and go unflagged. The test treats every Boolean mask as a case to reason about, not as an estimate of its probability. If parity is wrong, downstream logic still sees a value; it is responsible for rejecting it. This is a combinational simulation, not a timing or CDC analysis.
