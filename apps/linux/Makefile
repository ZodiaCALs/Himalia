CC ?= gcc
CFLAGS ?= -O2 -Wall -Wextra -I../../crates/himalia-core/include
LDFLAGS ?= -L../../target/release -lhimalia_core -Wl,-rpath,'$$ORIGIN'

.PHONY: all clean self-test
all: himalia-linux
himalia-linux: src/main.c
	$(CC) $(CFLAGS) -o $@ $< $(LDFLAGS)
self-test: himalia-linux
	./himalia-linux --self-test
clean:
	rm -f himalia-linux
