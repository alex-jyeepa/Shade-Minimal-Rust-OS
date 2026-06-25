.PHONY: user

# Compile user programs in src/bin
user: user/hello

user/hello: src/bin/hello.rs
	cargo rustc --release --bin hello -- \
		-C linker-flavor=ld \
		-C link-args="-Ttext-segment=5000000 -Trodata-segment=5100000" \
		-C relocation-model=static
	mkdir -p user
	cp target/x86_64-siso_os/release/debug/hello user/