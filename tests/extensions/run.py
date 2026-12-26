#!/usr/bin/env python3
"""Run the extension tests headless and check what the pages show.

usage: run.py [path/to/servox] [page.html …]
"""
import concurrent.futures
import pathlib
import re
import shutil
import subprocess
import sys
import threading

TESTS = pathlib.Path(__file__).resolve().parent
TIMEOUT = 60  # seconds per page, on a loaded machine
WORKERS = 4
PAGE_TEXT = re.compile(r"PAGE TEXT\n(.*?)\nPAGE END", re.S)
FAILURE = re.compile(r"❌|FAILED|undefined|WASM error|Cannot compile")

# What each page has to show
EXPECTED = {
    "test-all.html": ["add(2,3) = 5", "box[0] = 42", "box.val = 42", "box.val = 77 (setter)", "globalBox.val = 99",
                      "toString: box{val=77}", "ALL TESTS COMPLETE"],
    "test-array-new-data-direct.html": ["WASM loaded with array.new_data", 'box = Box{val="hello"}', "box[0] = hello"],
    "test-array-new-fixed.html": ["WASM loaded with array.new_fixed", 'box = Box{val="hello"}', "box[0] = hello"],
    "test-typescript.html": ["Hello from external TypeScript file!", "42 + 8 = 50", "Servo User, age 25",
                             'Generic: 123, "TypeScript Works!"', "All Tests Passed!"],
    "test-typescript-module.html": ["module says 42"],
    "test-compile-errors.html": ["TypeScript error event", "WebAssembly error event", "later scripts run"],
    "test-wasm-binary.html": ["Binary WASM loaded! getValue() = 42"],
    "test-wasm-gc-global.html": ["box = Box{val=42}", "box[0] = 42", "box.val = 10"],
    "test-wasm-gc-immutable.html": ["read 7", "TypeError", "still 7"],
    "test-wasm-gc-string.html": ['Box: Box{val="hello"}', 'box.val correctly returned "hello"',
                                 "After set, box.val = hi", "After new box2.val = hi"],
    "test-wasm-gc-struct.html": ["box[0] = 42", "box.val = 42", "Property setter works! box[0] = 99",
                                 "After modification: box{val=99}"],
    "test-wasm-gc-tostring.html": ["Box: box{val=42}", "box[0] = 42", "After set, box[0] = 99"],
    "test-wasm-imports.html": ["ALL TESTS PASSED!"],
    "test-wast-external.html": ["WAST loaded! add(5,3) = 8"],
    "test-wast-inline.html": ["WASM loaded! getValue() = 123"],
}
# Not run: `struct.new $Box "hello"` is not valid WebAssembly text
INVALID = {"test-wasm-gc-string-magic.html"}


def page_text(servox: str, page: str) -> str:
    """What the page shows, or the complete output of the browser if it never got that far."""
    command = [servox, "--headless", f"--userscripts={TESTS / 'userscripts'}", (TESTS / page).as_uri()]
    output = ""
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, errors="replace") as browser:
        killer = threading.Timer(TIMEOUT, browser.kill)
        killer.start()
        for line in browser.stdout:
            output += line
            if "PAGE END" in line:
                break
        killer.cancel()
        browser.kill()
    match = PAGE_TEXT.search(output)
    return match[1] if match else f"FAILED to show the page:\n{output[-2000:]}"


def main() -> int:
    arguments = sys.argv[1:]
    pages = [argument for argument in arguments if argument.endswith(".html")] or sorted(EXPECTED)
    servox = next((argument for argument in arguments if not argument.endswith(".html")), shutil.which("servox"))
    unlisted = {path.name for path in TESTS.glob("*.html")} - EXPECTED.keys() - INVALID
    failures = len(unlisted)
    for page in sorted(unlisted):
        print(f"❌ {page}: nothing expected of it in {__file__}")
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        for page, text in zip(pages, pool.map(lambda page: page_text(servox, page), pages)):
            missing = [expected for expected in EXPECTED[page] if expected not in text]
            failed = bool(missing or FAILURE.search(text))
            failures += failed
            print(f"{'❌' if failed else '✅'} {page}")
            if failed:
                print(f"   missing: {missing}\n   shown:\n" + "\n".join(f"      {line}" for line in text.splitlines()))
    print(f"{failures} failed" if failures else "all passed")
    return failures > 0


if __name__ == "__main__":
    sys.exit(main())
