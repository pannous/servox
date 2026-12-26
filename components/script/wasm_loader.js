// Runs a module from a <script type="text/wast"> or <script type="application/wasm"> element:
// instantiates it, and exposes its exports as globals with readable GC objects and strings.
// Called by wasm_compiler.rs. `structName` is only a label for printing structs, and
// `callback` is the inline content of a script element with a src attribute.
(function (encodedModule, structName, callback) {
    "use strict";
    const LOADED_EVENT = "wasmloaded";
    const ERROR_EVENT = "wasmerror";
    // Exports by which a module lets JS create its strings, which are arrays of i8
    const NEW_STRING = "newString";
    const SET_STRING_BYTE = "string_set_byte";

    const STRUCT_TAG = "WasmGcStruct";
    const STRING_TAG = "WasmGcString";
    const GC_TAGS = [STRUCT_TAG, STRING_TAG, "WasmGcArray"];

    const targetOfProxy = new WeakMap();
    let exports;

    const tagOf = object => object[Symbol.toStringTag];

    const isGcObject = value =>
        value !== null && typeof value === "object" && !targetOfProxy.has(value) &&
        Object.getPrototypeOf(value) === null && GC_TAGS.includes(tagOf(value));

    const decode = string => new TextDecoder().decode(Uint8Array.from(string));

    function encode(text) {
        if (!exports[NEW_STRING] || !exports[SET_STRING_BYTE])
            return text;
        const bytes = new TextEncoder().encode(text);
        const string = exports[NEW_STRING](bytes.length);
        bytes.forEach((byte, index) => exports[SET_STRING_BYTE](string, index, byte));
        return string;
    }

    function describe(object) {
        if (tagOf(object) === STRING_TAG)
            return decode(object);
        const show = value =>
            isGcObject(value) && tagOf(value) === STRING_TAG ? `"${decode(value)}"` : String(value);
        if (tagOf(object) !== STRUCT_TAG)
            return `[${Array.from(object, show).join(", ")}]`;
        const fields = [];
        for (const name in object)
            fields.push(`${name}=${show(object[name])}`);
        return `${structName}{${fields.join(", ")}}`;
    }

    const gcObjectHandler = {
        get(object, key) {
            switch (key) {
                case "toString":
                    return () => describe(object);
                case Symbol.toPrimitive:
                    return hint => hint === "number" ? NaN : describe(object);
                case Symbol.toStringTag:
                    return tagOf(object) === STRUCT_TAG ? structName : tagOf(object);
            }
            const value = object[key];
            return isGcObject(value) && tagOf(value) === STRING_TAG ? decode(value) : toJs(value);
        },
        // DONE: Enforce field mutability (the engine throws a TypeError for immutable fields)
        set(object, key, value) {
            object[key] = toWasm(value);
            return true;
        },
    };

    function toJs(value) {
        if (!isGcObject(value))
            return value;
        const proxy = new Proxy(value, gcObjectHandler);
        targetOfProxy.set(proxy, value);
        return proxy;
    }

    function toWasm(value) {
        if (typeof value === "string")
            return encode(value);
        if (typeof value === "object" && value !== null)
            return targetOfProxy.get(value) ?? value;
        return value;
    }

    // Calls with a fixed number of arguments are several times faster than spreading them.
    const WRAPPERS_BY_ARITY = [
        call => () => toJs(call()),
        call => a => toJs(call(toWasm(a))),
        call => (a, b) => toJs(call(toWasm(a), toWasm(b))),
        call => (a, b, c) => toJs(call(toWasm(a), toWasm(b), toWasm(c))),
        call => (a, b, c, d) => toJs(call(toWasm(a), toWasm(b), toWasm(c), toWasm(d))),
    ];
    const wrapAnyArity = call => (...args) => toJs(call(...args.map(toWasm)));

    const wrapFunction = call => (WRAPPERS_BY_ARITY[call.length] ?? wrapAnyArity)(call);

    // Imports are looked up as `module.name` and then as a global `name`. Functions that
    // don't exist yet are resolved when called, as later scripts may define them.
    function resolveImports(module) {
        const imports = {};
        for (const { module: namespace, name, kind } of WebAssembly.Module.imports(module)) {
            const value = window[namespace]?.[name] ?? window[name];
            imports[namespace] ??= {};
            imports[namespace][name] =
                value === undefined && kind === "function" ? (...args) => window[name](...args) : value;
        }
        return imports;
    }

    function exposeExports() {
        for (const [name, value] of Object.entries(exports)) {
            if (typeof value === "function") {
                window[name] = wrapFunction(value);
            } else if (value instanceof WebAssembly.Global && isGcObject(value.value)) {
                window[name] = toJs(value.value);
                window[`${name}_global`] = value;
            } else {
                window[name] = value;
            }
        }
    }

    function finish() {
        try {
            callback?.call(window);
        } finally {
            window.dispatchEvent(new Event(LOADED_EVENT));
        }
    }

    try {
        const module = new WebAssembly.Module(Uint8Array.fromBase64(encodedModule));
        exports = new WebAssembly.Instance(module, resolveImports(module)).exports;
        exposeExports();
    } catch (error) {
        console.error("WASM error:", error);
        window.dispatchEvent(new CustomEvent(ERROR_EVENT, { detail: error }));
        return;
    }

    // Exports are usable by the next script already; listeners in later scripts get the event.
    if (document.readyState === "loading")
        document.addEventListener("DOMContentLoaded", finish, { once: true });
    else
        setTimeout(finish);
})
