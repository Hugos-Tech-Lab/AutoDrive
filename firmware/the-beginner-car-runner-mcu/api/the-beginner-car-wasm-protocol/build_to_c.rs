use std::fmt::Write;
use syn::{Result, Type};

use crate::ApiFunction;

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

pub fn generate_header(functions: &[ApiFunction]) -> Result<String> {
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
        let name = function.name.to_string();
        let mut args = Vec::new();
        let mut return_type = "void";

        // Handle return type first so `out` is placed as the first parameter for tuples
        match &function.return_type {
            Some(Type::Tuple(tuple)) if !tuple.elems.is_empty() => {
                let struct_name = format!("{name}_ret_t");

                writeln!(output, "typedef struct {{").unwrap();
                for (idx, elem_ty) in tuple.elems.iter().enumerate() {
                    let c_type = rust_type_to_c(elem_ty)?;
                    writeln!(output, "    {c_type} field_{idx};").unwrap();
                }
                writeln!(output, "}} {struct_name};\n").unwrap();

                args.push(format!("{struct_name} *out"));
            }
            Some(Type::Tuple(_)) | None => {
                return_type = "void";
            }
            Some(ty) => {
                return_type = rust_type_to_c(ty)?;
            }
        }

        // Preserve Rust documentation comments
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

        // Append standard input arguments after `out` (if any)
        for (arg_name, ty) in &function.args {
            let c_type = if name == "print" && arg_name == "ptr" {
                "const char *"
            } else {
                rust_type_to_c(ty)?
            };

            args.push(format!("{c_type} {arg_name}"));
        }

        let args_str = if args.is_empty() {
            "void".to_string()
        } else {
            args.join(", ")
        };

        writeln!(
            output,
            "__attribute__((import_module(\"host\"), import_name(\"{name}\")))"
        )
        .unwrap();

        writeln!(output, "extern {return_type} {name}({args_str});\n").unwrap();
    }

    writeln!(output, "#ifdef __cplusplus").unwrap();
    writeln!(output, "}}").unwrap();
    writeln!(output, "#endif\n").unwrap();

    writeln!(output, "#endif // THE_BEGINNER_H").unwrap();

    Ok(output)
}
