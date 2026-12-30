unbricked: unbricked.o unbricked.sym input.o
	rgblink -o unbricked.gb unbricked.o input.o
	rgbfix -v -p 0xFF unbricked.gb

unbricked.o: unbricked.asm
	rgbasm -o unbricked.o unbricked.asm

unbricked.sym: unbricked.o input.o
	rgblink -n unbricked.sym unbricked.o input.o

input.o: input.asm
	rgbasm -o input.o input.asm