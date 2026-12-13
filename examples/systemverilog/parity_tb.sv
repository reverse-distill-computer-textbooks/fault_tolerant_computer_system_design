`timescale 1ns/1ps
module parity_tb;
    localparam int W = 4;
    logic [W-1:0] sent;
    logic [W:0] mask;
    wire [W:0] codeword;
    wire [W-1:0] delivered;
    wire error;
    integer checks = 0, undetected_double = 0;

    parity_encode #(.W(W)) tx(sent, codeword);
    parity_check #(.W(W)) rx(codeword ^ mask, delivered, error);

    initial begin
        for (integer d = 0; d < (1 << W); d++) begin
            for (integer m = 0; m < (1 << (W+1)); m++) begin
                sent = d[W-1:0];
                mask = m[W:0];
                #1;
                if (error !== (($countones(mask) % 2) == 1))
                    $fatal(1, "d=%0d mask=%0d bad parity indication", d, m);
                if (delivered !== (sent ^ mask[W-1:0]))
                    $fatal(1, "d=%0d mask=%0d bad payload wiring", d, m);
                if ($countones(mask) == 2 && !error && delivered != sent)
                    undetected_double++;
                checks++;
            end
        end
        if (checks != 512 || undetected_double != 160)
            $fatal(1, "unexpected test totals");
        $display("PASS: %0d word/mask cases, %0d undetected two-bit corruptions",
                 checks, undetected_double);
        $finish;
    end
endmodule
