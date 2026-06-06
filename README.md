# CPU simulator

I made this project during a CPSC121 lab and it follows the spec of the CPU defined in the lab instructions.

## Instruction set:

| Instruction | Argument 1 | Argument 2 | Behaviour                                                                                       |
|-------------|------------|------------|-------------------------------------------------------------------------------------------------|
| irmov       | value      | register   | Loads a value into a given register                                                             |
| add         | register a | register b | Sets the value in register b to the result of the sum of the values of register b and a         |
| sub         | register a | register b | Sets the value in register b to the result of the difference of the values of register b and a  |
| and         | register a | register b | Sets the value in register b to the result of the bitwise and of the values of register b and a |
| jmp         | target pc  | -          | Sets the program counter to a given value                                                       |
| jle         | target pc  | -          | Jumps if and only if the previous instruction resulted in an ALU output less than or equal to 0 |
| halt        | -          | -          | Halts the program and returns the value in r1                                                   |


## Example program:

`program.asm` calculates the 15th triangle number (15+14+...+2+1)

```
irmov 1 r2 // used to decrement r1 each loop
irmov 15 r1 // the current number (starts at 15, then goes 14, 13, etc.)
irmov 0 r0 // the sum so far
and r1 r1 // puts the value of r1 into the ALU result
jle 8 // if the current number is <=0, return the sum
add r1 r0 // add the current number to the sum
sub r2 r1 // decrement r1
jmp 3 // jump back to `and r1 r1`
halt
```

Here's an interpretation in Python as well:

```py
r2 = 1
r1 = 15
r0 = 0

while r1 > 0:
    r0 += r1
    r1 -= r2

return r0
```