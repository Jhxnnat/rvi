addi x3, x3, 4

while:
	// while x1 < x3
	// x1++
	addi x1, x1, 1
	beq  x3, x1, end
	addi x2, x2, 7

end:
	addi x1, x1, 1  // + 1

