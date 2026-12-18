use std::path::Path;

const DEST_DIR: &str = "../../../auto-drive-editor/src/";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=bindings");

    if std::env::var("PROTOC").is_err() {
        let protoc = std::path::PathBuf::from("external/protoc-36.2-win64/bin/protoc.exe");

        if !protoc.exists() {
            return Err(format!("protoc not found at: {}", protoc.display()).into());
        }

        println!("cargo:rustc-env=PROTOC={}", protoc.display());
        unsafe { std::env::set_var("PROTOC", &protoc) };
    }

    let proto_file = "auto_drive_edge_service/v1/auto_drive_edge_service/v1/auto_drive_edge.proto";

    println!("cargo:rerun-if-changed={proto_file}");

    tonic_prost_build::configure().compile_protos(&[proto_file], &["."])?;

    let dest_dir = Path::new(DEST_DIR);
    assert!(
        dest_dir.is_dir(),
        "Destination directory does not exist: {}",
        dest_dir.display()
    );

    // As of 17th Dec. 2026, the web editor is written in JavaScript and therefore does not benefit from these types.
    // If in the future the editor does migrate to TypeScript, expose these files.
    // const INPUT_FILES: &[&str] = &[
    //     "ts/LogComponentOrigin.ts",
    //     "ts/LogLevel.ts",
    //     "ts/LogMessage.ts",
    // ];
    // for src_str in INPUT_FILES {
    //     println!("cargo:rerun-if-changed={}", src_str);

    //     let src_path = Path::new(src_str);

    //     if src_path.exists() {
    //         let file_name = src_path.file_name().expect("Invalid file path");
    //         let dest_path = dest_dir.join(file_name);

    //         std::fs::copy(src_path, &dest_path)
    //             .unwrap_or_else(|e| panic!("Failed to copy {} to {:?}: {}", src_str, dest_path, e));
    //     }
    // }

    Ok(())
}
