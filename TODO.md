# TODO  

## Scripts  
- `sync-upstream.sh`: `-X theirs` silently overwrites fork changes, everything is committed with an empty message, and `STASHED` is never set. The upstream merge needs a person or agent to resolve conflicts.  
- `build.sh` and `tests/extensions/test-typescript.sh` run `killall -SIGKILL servo`: kills foreign processes, and misses `servox`.  
- `homebrew-servox/release.sh` and `tests/extensions/test-typescript.sh` still look in `/opt/cargo`; ask `cargo metadata` as `release.sh` does. Both release scripts pack in `/tmp`.  

## Wasm  
- mozjs: GC field names are not serialized, so a module restored from the compile cache may lose them.  
- `tests/extensions/test-wasm-gc-string-magic.html` uses `struct.new $Box "hello"`, which is not valid WAT; decide whether to rewrite the test.  
- `test-array-new-data.wat`, `test-wat-compile.rs` and `components/script/test-wasm-gc-simple.wasm` belong in `tests/extensions`.  

## Repository  
- The global `md-line-breaks` commit hook adds trailing spaces to upstream's `*.md` files (61 here, about 24 in mozjs): needless merge conflicts.  
- `_` in the root is a tracked build log from December 2025; delete it.  
- `CLAUDE.md` is outdated: SpiderMonkey is ESR 153, not 140.  
- `CLANG_PATH` in `.cargo/config.toml` works around https://github.com/rust-lang/rust-bindgen/issues/3397; remove once bindgen handles LLVM 23.  
- `fix-libs.sh` only handles the debug and release profiles, and `build_commands.py` downgrades its failure to a warning. `production` runs without it.  
- With the devtools server on (our default), every page logs `[debugger] Uncaught exception … does not refer to a JS script`; the December 2025 build does too.  
- The favourites bar (`ports/servoshell/desktop/favorites.rs`) was ported to the new egui code but has no test.  
- `release.sh` packs the `release` profile instead of the faster `production`, and starts with a `cd` to `/opt/other/servo-light`.  
- Homebrew refuses to link or upgrade `servox` until the tap `pannous/servox` is trusted; 2026.12.26 was linked by hand.  
