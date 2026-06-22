fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("CARGO_FEATURE_ASYNC").is_ok() {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")?;
        let proto_dir = std::path::Path::new(&manifest_dir)
            .parent()
            .expect("manifest dir has no parent")
            .join("solpipe-market/catscope/proto");

        println!("cargo:rerun-if-changed={}", proto_dir.display());

        tonic_build::configure()
            .build_server(false)
            .compile_protos(
                &[
                    proto_dir.join("catscope.proto"),
                    proto_dir.join("echo.proto"),
                ],
                &[&proto_dir],
            )?;
    }

    Ok(())
}
