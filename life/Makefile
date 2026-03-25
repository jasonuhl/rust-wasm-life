app := life
targets := pkg/life_bg.wasm pkg/life_bg.wasm.d.ts pkg/life.js pkg/life.d.ts pkg/package.json

.PHONY: all
all: $(targets)

$(targets): src/lib.rs .build-container
	docker run -it -v $(shell pwd):/source jasonuhl/$(app)-build wasm-pack build --target web

.PHONY: clean
clean:
	rm -f $(targets)

.PHONY: mrproper
mrproper: clean
	rm -f .build-container

.build-container:
	docker build -t jasonuhl/$(app)-build .
	touch $@
