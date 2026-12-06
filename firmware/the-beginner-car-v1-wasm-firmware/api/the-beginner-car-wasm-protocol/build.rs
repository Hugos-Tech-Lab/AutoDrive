
use std::fmt::Write;

use syn::{
    Attribute, Ident, Item, ItemMacro, Result, Token, Type,
    parse::{Parse, ParseStream, Parser},
    punctuated::Punctuated,
};

struct ApiFunction {
    attrs: Vec<Attribute>,
    name: Ident,
    args: Vec<(Ident, Type)>,
    return_type: Option<Type>,
}

impl Parse for ApiFunction {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;

        input.parse::<Token![fn]>()?;
        let name: Ident = input.parse()?;

        let content;
        syn::parenthesized!(content in input);

        let args = Punctuated::<syn::PatType, Token![,]>::parse_terminated(&content)?
            .into_iter()
            .map(|arg| {
                let ident = match *arg.pat {
                    syn::Pat::Ident(pat) => pat.ident,
                    _ => panic!("Expected a simple argument name"),
                };

                (ident, *arg.ty)
            })
            .collect();

        let return_type = if input.peek(Token![->]) {
            input.parse::<Token![->]>()?;
            Some(input.parse()?)
        } else {
            None
        };

        Ok(Self {
            attrs,
            name,
            args,
            return_type,
        })
    }
}

// =========================================================
// RUST TYPE MAPPINGS
// =========================================================

fn rust_type_to_c(ty: &Type) -> Result<&'static str> {
    let Type::Path(path) = ty else {
        return Err(syn::Error::new_spanned(ty, "Unsupported C type"));
    };

    let name = path
        .path
        .get_ident()
        .ok_or_else(|| syn::Error::new_spanned(ty, "Unsupported C type"))?
        .to_string();

    match name.as_str() {
        "u8" => Ok("uint8_t"),
        "i8" => Ok("int8_t"),
        "u16" => Ok("uint16_t"),
        "i16" => Ok("int16_t"),
        "u32" => Ok("uint32_t"),
        "i32" => Ok("int32_t"),
        "u64" => Ok("uint64_t"),
        "i64" => Ok("int64_t"),
        "f32" => Ok("float"),
        "f64" => Ok("double"),
        _ => Err(syn::Error::new_spanned(
            ty,
            format!("Unsupported Rust type: {name}"),
        )),
    }
}

fn rust_type_to_js_signature(ty: &Type) -> Result<&'static str> {
    match rust_type_to_c(ty)? {
        "uint8_t" => Ok("unsigned char"),
        "int8_t" => Ok("char"),
        "uint16_t" => Ok("unsigned short"),
        "int16_t" => Ok("short"),
        "uint32_t" => Ok("unsigned int"),
        "int32_t" => Ok("int"),
        "uint64_t" => Ok("unsigned long long"),
        "int64_t" => Ok("long long"),
        "float" => Ok("float"),
        "double" => Ok("double"),
        _ => Err(syn::Error::new_spanned(
            ty,
            "Unsupported JavaScript signature type",
        )),
    }
}

// =========================================================
// NAMING
// =========================================================

fn to_camel_case(name: &str) -> String {
    let mut result = String::new();
    let mut uppercase_next = false;

    for (i, ch) in name.chars().enumerate() {
        if ch == '_' || ch == '-' {
            uppercase_next = true;
        } else if i == 0 {
            result.push(ch.to_ascii_lowercase());
        } else if uppercase_next {
            result.push(ch.to_ascii_uppercase());
            uppercase_next = false;
        } else {
            result.push(ch);
        }
    }

    result
}

// =========================================================
// API EXTRACTION
// =========================================================

fn extract_functions(mac: &ItemMacro) -> Result<Vec<ApiFunction>> {
    let parser = Punctuated::<ApiFunction, Token![;]>::parse_terminated;

    Ok(parser.parse2(mac.mac.tokens.clone())?.into_iter().collect())
}

fn find_api_functions(syntax: &syn::File) -> Result<Vec<ApiFunction>> {
    let api_macro = syntax.items.iter().find_map(|item| {
        if let Item::Macro(ItemMacro { mac, .. }) = item {
            if mac.path.is_ident("define_wasm_api") {
                return Some(item);
            }
        }

        None
    });

    let Some(Item::Macro(api_macro)) = api_macro else {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "Could not find define_wasm_api! invocation",
        ));
    };

    extract_functions(api_macro)
}

// =========================================================
// C HEADER GENERATION
// =========================================================

fn generate_header(syntax: &syn::File) -> Result<String> {
    let functions = find_api_functions(syntax)?;

    let mut output = String::new();

    writeln!(output, "#ifndef THE_BEGINNER_H").unwrap();
    writeln!(output, "#define THE_BEGINNER_H\n").unwrap();

    writeln!(output, "#include <stdint.h>\n").unwrap();

    writeln!(output, "#ifdef __cplusplus").unwrap();
    writeln!(output, "extern \"C\" {{").unwrap();
    writeln!(output, "#endif\n").unwrap();

    writeln!(
        output,
        "// ---------------------------------------------------------"
    )
    .unwrap();

    writeln!(
        output,
        "// FFI Imports (Mapped to the \"host\" module in WebAssembly)"
    )
    .unwrap();

    writeln!(
        output,
        "// ---------------------------------------------------------\n"
    )
    .unwrap();

    for function in functions {
        // Preserve Rust documentation comments.
        for attr in &function.attrs {
            if attr.path().is_ident("doc") {
                if let syn::Meta::NameValue(meta) = &attr.meta {
                    if let syn::Expr::Lit(expr) = &meta.value {
                        if let syn::Lit::Str(doc) = &expr.lit {
                            writeln!(output, "/** {} */", doc.value().trim()).unwrap();
                        }
                    }
                }
            }
        }

        let name = function.name.to_string();

        let return_type = match &function.return_type {
            Some(ty) => rust_type_to_c(ty)?,
            None => "void",
        };

        let args = function
            .args
            .iter()
            .map(|(arg_name, ty)| {
                let c_type = if name == "print" && arg_name == "ptr" {
                    "const char *"
                } else {
                    rust_type_to_c(ty)?
                };

                Ok(format!("{c_type} {arg_name}"))
            })
            .collect::<Result<Vec<_>>>()?;

        let args = if args.is_empty() {
            "void".to_string()
        } else {
            args.join(", ")
        };

        writeln!(
            output,
            "__attribute__((import_module(\"host\"), import_name(\"{name}\")))"
        )
        .unwrap();

        writeln!(
            output,
            "extern {return_type} {name}({args});\n"
        )
        .unwrap();
    }

    writeln!(output, "#ifdef __cplusplus").unwrap();
    writeln!(output, "}}").unwrap();
    writeln!(output, "#endif\n").unwrap();

    writeln!(output, "#endif // THE_BEGINNER_H").unwrap();

    Ok(output)
}

// =========================================================
// JAVASCRIPT HOST FUNCTIONS GENERATION
// =========================================================

fn generate_host_functions(syntax: &syn::File) -> Result<String> {
    let functions = find_api_functions(syntax)?;

    let mut output = String::new();

    writeln!(output, "export const HOST_FUNCTIONS = [").unwrap();

    for function in functions {
        let name = function.name.to_string();
        let signature_name = to_camel_case(&name);

        let return_type = match &function.return_type {
            Some(ty) => rust_type_to_js_signature(ty)?,
            None => "void",
        };

        let args = function
            .args
            .iter()
            .map(|(arg_name, ty)| {
                let arg_type = if name == "print" && arg_name == "ptr" {
                    "char"
                } else {
                    rust_type_to_js_signature(ty)?
                };

                Ok(format!("{arg_type} {arg_name}"))
            })
            .collect::<Result<Vec<_>>>()?;

        let args = if args.is_empty() {
            "void".to_string()
        } else {
            args.join(", ")
        };

        let signature = format!("{return_type} {signature_name}({args})");

        writeln!(
            output,
            "  {{ signature: \"{signature}\", importName: \"{name}\" }},"
        )
        .unwrap();
    }

    writeln!(output, "];").unwrap();

    Ok(output)
}

// =========================================================
// BUILD SCRIPT
// =========================================================

fn main() {
    let api_path = "src/lib.rs";

    println!("cargo:rerun-if-changed={api_path}");

    let source = std::fs::read_to_string(api_path)
        .expect("Failed to read API definition");

    let syntax = syn::parse_file(&source)
        .expect("Failed to parse API definition");

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    let manifest_path = std::path::Path::new(&manifest_dir);

    // -----------------------------------------------------
    // Generate C header
    // -----------------------------------------------------

    let header = generate_header(&syntax)
        .expect("Failed to generate C header");

    let c_target_dir = manifest_path
        .join("../../../../auto-drive-sdk-c");

    let header_path = c_target_dir
        .join("the_beginner_car_wasm_protocol.h");

    std::fs::write(&header_path, header)
        .unwrap_or_else(|e| {
            panic!(
                "Failed to write C header at {}: {e}",
                header_path.display()
            )
        });

    println!(
        "cargo:info=Generated C header: {}",
        header_path.display()
    );

    // -----------------------------------------------------
    // Generate JavaScript host functions
    // -----------------------------------------------------

    let host_functions = generate_host_functions(&syntax)
        .expect("Failed to generate JavaScript host functions");

    let js_target_dir = manifest_path
        .join("../../../../auto-drive-editor");

    let js_path = js_target_dir
        .join("host_functions.js");

    std::fs::write(&js_path, host_functions)
        .unwrap_or_else(|e| {
            panic!(
                "Failed to write JavaScript host functions at {}: {e}",
                js_path.display()
            )
        });

    println!(
        "cargo:info=Generated JavaScript host functions: {}",
        js_path.display()
    );
}
