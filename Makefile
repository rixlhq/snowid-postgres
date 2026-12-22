PG_CONFIG ?= pg_config
PG_MAJOR := $(shell "$(PG_CONFIG)" --version | sed -E 's/^PostgreSQL ([0-9]+).*/\1/')
CARGO_PGRX ?= cargo pgrx

.PHONY: all package install test clean

all: package

package:
	$(CARGO_PGRX) package --profile release --pg-config "$(PG_CONFIG)" --no-default-features --features pg$(PG_MAJOR)

install:
	$(CARGO_PGRX) install --profile release --pg-config "$(PG_CONFIG)" --no-default-features --features pg$(PG_MAJOR)

test:
	$(CARGO_PGRX) test pg$(PG_MAJOR) --profile release

clean:
	cargo clean
