#!/bin/bash

set -u

wsm="./le2be.wasm"

run_wasi() {
	mode="$1"

	cat /dev/stdin |
		wasmtime \
			run \
			--env ENV_CHUNK_SIZE="${1}" \
			"${wsm}"
}

le2be2le(){
  run_wasi $1 |
    run_wasi $1
}

echo le2be
printf '3776' | xxd -r -ps | run_wasi WORD | xxd
printf '01234567' | xxd -r -ps | run_wasi DWORD | xxd
printf '0123456789abcdef' | xxd -r -ps | run_wasi QWORD | xxd
printf 'cafef00d0000beefface864299792458' | xxd -r -ps | run_wasi DQWORD | xxd
echo

echo le2be2le
printf '3776' | xxd -r -ps | le2be2le WORD | xxd
printf '01234567' | xxd -r -ps | le2be2le DWORD | xxd
printf '0123456789abcdef' | xxd -r -ps | le2be2le QWORD | xxd
printf 'cafef00d0000beefface864299792458' | xxd -r -ps | le2be2le DQWORD | xxd
echo
