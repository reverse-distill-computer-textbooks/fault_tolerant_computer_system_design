// Educational combinational encode/check blocks for a positive word width.
module parity_encode #(parameter int W = 4) (
    input  wire [W-1:0] payload,
    output wire [W:0]   codeword
);
    assign codeword = {^payload, payload};
endmodule

module parity_check #(parameter int W = 4) (
    input  wire [W:0]   received,
    output wire [W-1:0] payload,
    output wire         error
);
    assign payload = received[W-1:0];
    assign error   = ^received;
endmodule
