irmov 1 r2 // used to decrement r1 each loop
irmov 15 r1 // the current number (starts at 15, then goes 14, 13, etc.)
irmov 0 r0 // the sum so far
and r1 r1 // puts the value of r1 into the ALU result
jle 8 // if the current number is <=0, return the sum
add r1 r0 // add the current number to the sum
sub r2 r1 // decrement r1
jmp 3 // jump back to `and r1 r1`
halt
