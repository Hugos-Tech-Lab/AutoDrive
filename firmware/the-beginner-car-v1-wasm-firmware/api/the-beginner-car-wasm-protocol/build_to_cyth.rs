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

        let return_type = match &function.return_type {
            Some(ty) => rust_type_to_cyth_signature(ty)?,
            None => "void",
        };

        let args = function
            .args
            .iter()
            .map(|(arg_name, ty)| {
                let arg_type = rust_type_to_cyth_signature(ty)?;
                Ok(format!("{arg_type} {arg_name}"))
            })
            .collect::<Result<Vec<_>>>()?
            .join(", ");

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
