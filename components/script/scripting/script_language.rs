/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Languages other than JavaScript that `<script>` elements accept. They are compiled to
//! JavaScript before the regular classic or module script steps run.

use js::context::JSContext;
use servo_url::ServoUrl;

use crate::dom::console::Console;
use crate::dom::globalscope::GlobalScope;
use crate::dom::html::scripting::htmlscriptelement::ScriptType;
use crate::typescript_compiler::compile_typescript_to_js;
use crate::wasm_compiler::compile_wat_to_js;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum ScriptLanguage {
    JavaScript,
    TypeScript,
    WebAssembly,
}

use ScriptLanguage::*;

/// Values of the `type` attribute, with the script type the compiled script runs as.
const LANGUAGE_OF_TYPE_ATTRIBUTE: &[(&str, ScriptLanguage, ScriptType)] = &[
    ("text/typescript", TypeScript, ScriptType::Classic),
    ("typescript", TypeScript, ScriptType::Classic),
    ("module-typescript", TypeScript, ScriptType::Module),
    ("text/wast", WebAssembly, ScriptType::Classic),
    ("text/wasm", WebAssembly, ScriptType::Classic),
    ("application/wasm", WebAssembly, ScriptType::Classic),
    ("binary/wasm", WebAssembly, ScriptType::Classic),
];

/// File extensions of external scripts, for elements without a specific `type` attribute.
const LANGUAGE_OF_EXTENSION: &[(&str, ScriptLanguage, ScriptType)] = &[
    (".ts", TypeScript, ScriptType::Classic),
    (".mts", TypeScript, ScriptType::Module),
    (".wat", WebAssembly, ScriptType::Classic),
    (".wast", WebAssembly, ScriptType::Classic),
    (".wasm", WebAssembly, ScriptType::Classic),
];

impl ScriptLanguage {
    pub(crate) fn from_type_attribute(value: &str) -> Option<(Self, ScriptType)> {
        let value = value.trim_ascii();
        LANGUAGE_OF_TYPE_ATTRIBUTE
            .iter()
            .find(|(name, ..)| value.eq_ignore_ascii_case(name))
            .map(|(_, language, script_type)| (*language, *script_type))
    }

    pub(crate) fn from_url(url: &ServoUrl) -> Option<(Self, ScriptType)> {
        LANGUAGE_OF_EXTENSION
            .iter()
            .find(|(extension, ..)| url.path().ends_with(extension))
            .map(|(_, language, script_type)| (*language, *script_type))
    }

    /// Compile `source` to JavaScript. Errors are reported to the console of the page.
    /// `callback` is JavaScript that runs once a WebAssembly module has been instantiated.
    pub(crate) fn compile(
        self,
        cx: &mut JSContext,
        global: &GlobalScope,
        source: &[u8],
        url: &ServoUrl,
        callback: Option<&str>,
    ) -> Result<String, ()> {
        let compiled = match self {
            JavaScript => str::from_utf8(source)
                .map(str::to_owned)
                .map_err(|error| error.to_string()),
            TypeScript => str::from_utf8(source)
                .map_err(|error| error.to_string())
                .and_then(|source| {
                    compile_typescript_to_js(source, url.as_str())
                        .map_err(|error| error.to_string())
                }),
            WebAssembly => {
                compile_wat_to_js(source, url.as_str(), callback).map_err(|error| error.to_string())
            },
        };
        compiled.map_err(|error| {
            Console::internal_error(cx, global, format!("Cannot compile {url}: {error}"))
        })
    }
}
