use syn::{
    Attribute, Ident, Item, ItemMacro, Result, Token, Type,
    parse::{Parse, ParseStream, Parser},
    punctuated::Punctuated,
};

pub mod build_to_c;
pub mod build_to_cyth;

pub struct ApiFunction {
    pub attrs: Vec<Attribute>,
    pub name: Ident,
    pub args: Vec<(Ident, Type)>,
    pub return_type: Option<Type>,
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
// BUILD SCRIPT
// =========================================================

fn main() {
    let api_path = "src/lib.rs";

    println!("cargo:rerun-if-changed={api_path}");

    let source = std::fs::read_to_string(api_path).expect("Failed to read API definition");

    let syntax = syn::parse_file(&source).expect("Failed to parse API definition");

    let functions = find_api_functions(&syntax).expect("Failed to extract API functions");

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    let manifest_path = std::path::Path::new(&manifest_dir);

    // -----------------------------------------------------
    // Generate C header
    // -----------------------------------------------------

    let header = build_to_c::generate_header(&functions).expect("Failed to generate C header");

    let c_target_dir = manifest_path.join("../../../../auto-drive-sdk-c");

    let header_path = c_target_dir.join("the_beginner_car_wasm_protocol.h");

    std::fs::write(&header_path, header)
        .unwrap_or_else(|e| panic!("Failed to write C header at {}: {e}", header_path.display()));

    println!("cargo:info=Generated C header: {}", header_path.display());

    // -----------------------------------------------------
    // Generate Cyth host functions
    // -----------------------------------------------------

    let host_functions = build_to_cyth::generate_host_functions(&functions)
        .expect("Failed to generate Cyth host functions");

    let cyth_target_dir = manifest_path.join("../../../../auto-drive-editor");

    let cyth_path = cyth_target_dir.join("src/host_functions.js");

    std::fs::write(&cyth_path, host_functions).unwrap_or_else(|e| {
        panic!(
            "Failed to write Cyth host functions at {}: {e}",
            cyth_path.display()
        )
    });

    println!(
        "cargo:info=Generated Cyth host functions: {}",
        cyth_path.display()
    );
}
