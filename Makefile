.PHONY: all build test e2e ui app dmg win release-all launch clean

all: build

build:
	cargo build --release

test:
	cargo test

e2e: build
	python3 scripts/run_e2e_suite.py

ui: build
	./target/release/oxide-bridge ui --port 8787 --open

app:
	bash desktop/macos/build_app.sh

dmg:
	bash desktop/macos/build_dmg.sh

win:
	bash desktop/windows/build_win.sh

release-all: dmg win

launch: app
	open OxideBridge.app

clean:
	cargo clean
	rm -rf generated OxideBridge.app OxideBridge.dmg OxideBridge-Windows-x64.zip
