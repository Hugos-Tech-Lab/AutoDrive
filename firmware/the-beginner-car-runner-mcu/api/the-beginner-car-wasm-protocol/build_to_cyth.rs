use std::fmt::Write;
use syn::{Result, Type};

use crate::ApiFunction;

fn rust_type_to_cyth_signature(ty: &Type) -> Result<&'static str> {
    let Type::Path(path) = ty else {
        return Err(syn::Error::new_spanned(
            ty,
            "Unsupported Cyth signature type",
        ));
    };

    let name = path
        .path
        .get_ident()
        .ok_or_else(|| syn::Error::new_spanned(ty, "Unsupported Cyth signature type"))?
        .to_string();

    match name.as_str() {
        "u8" | "i8" | "u16" | "i16" | "u32" | "i32" | "u64" | "i64" => Ok("int"),
        "f32" | "f64" => Ok("float"),
        _ => Err(syn::Error::new_spanned(
            ty,
            format!("Unsupported Rust type: {name}"),
        )),
    }
}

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

pub fn generate_host_functions(functions: &[ApiFunction]) -> Result<String> {
    let mut output = String::new();

    writeln!(output, "export const HOST_FUNCTIONS = [").unwrap();

    for function in functions {
        let name = function.name.to_string();
        let signature_name = to_camel_case(&name);

        let mut args = Vec::with_capacity(function.args.len());
        let mut unsupported_arg = false;

        for (arg_name, ty) in &function.args {
            match rust_type_to_cyth_signature(ty) {
                Ok(arg_type) => args.push(format!("{arg_type} {arg_name}")),
                Err(err) => {
                    println!(
                        "cargo:warning=Skipping Cyth host function '{name}' (arg '{arg_name}'): {err}"
                    );
                    unsupported_arg = true;
                    break;
                }
            }
        }

        if unsupported_arg {
            continue;
        }

        let return_type = match &function.return_type {
            Some(Type::Tuple(tuple)) if tuple.elems.is_empty() => "void",
            Some(Type::Tuple(_)) => {
                args.push("int out_ptr".to_string());
                "void"
            }
            Some(ty) => match rust_type_to_cyth_signature(ty) {
                Ok(t) => t,
                Err(err) => {
                    println!("cargo:warning=Skipping Cyth host function '{name}': {err}");
                    continue;
                }
            },
            None => "void",
        };

        let args_str = args.join(", ");
        let signature = format!("{return_type} {signature_name}({args_str})");

        writeln!(
            output,
            "  {{ signature: \"{signature}\", importName: \"{name}\" }},"
        )
        .unwrap();
    }

    writeln!(output, "];").unwrap();

    Ok(output)
}
