/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Turns WebAssembly scripts, in the text or the binary format, into JavaScript that
//! instantiates the module and exposes its exports as globals.

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

/// A function expression that takes the encoded module, the struct name and the callback.
const LOADER: &str = include_str!("wasm_loader.js");

const DEFAULT_STRUCT_NAME: &str = "WasmGcStruct";

/// Compile `source` to JavaScript. `callback` is JavaScript to run once the module is loaded.
pub(crate) fn compile_wat_to_js(
    source: impl AsRef<[u8]>,
    filename: &str,
    callback: Option<&str>,
) -> Result<String, wat::Error> {
    let source = source.as_ref();
    let binary = wat::Parser::new().parse_bytes(Some(filename.as_ref()), source)?;
    let module = BASE64.encode(&binary);
    let struct_name = str::from_utf8(source)
        .ok()
        .and_then(first_struct_name)
        .unwrap_or(DEFAULT_STRUCT_NAME);
    let callback = match callback {
        Some(code) if !code.trim().is_empty() => format!("function () {{\n{code}\n}}"),
        _ => "null".to_owned(),
    };
    Ok(format!(
        "{}(\"{module}\", {}, {callback});",
        LOADER.trim_end(),
        serde_json::Value::from(struct_name),
    ))
}

/// The name of the first struct type: `$box` in `(type $box (struct …))`.
fn first_struct_name(source: &str) -> Option<&str> {
    source
        .split("(type")
        .skip(1)
        .filter_map(|definition| definition.trim_start().strip_prefix('$')?.split_once('('))
        .find(|(_, body)| body.trim_start().starts_with("struct"))
        .map(|(name, _)| name.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_wat() {
        let source = "(module (invalid syntax))";

        let result = compile_wat_to_js(source, "test.wat", None);
        assert!(result.is_err());
    }
}
