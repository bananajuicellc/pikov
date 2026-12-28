unbricked: unbricked.o unbricked.sym
	rgblink -o unbricked.gb unbricked.o
	rgbfix -v -p 0xFF unbricked.gb

unbricked.o: unbricked.asm
	rgbasm -o unbricked.o unbricked.asm

unbricked.sym: unbricked.o
	rgblink -n unbricked.sym unbricked.o
